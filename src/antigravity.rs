use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::core::HSTRING;
use windows::Data::Json::{JsonArray, JsonObject, JsonValue};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

use crate::approve::{self, Answer, Pending};
use crate::i18n::tr;
use crate::usage;

const POLL: Duration = Duration::from_millis(500);
const POLL_IDLE: Duration = Duration::from_millis(1500);
const POLL_CLOSED: Duration = Duration::from_secs(5);
const POLL_DISABLED: Duration = Duration::from_secs(15);
const POLL_ABSENT: Duration = Duration::from_secs(120);

#[derive(Debug, PartialEq)]
enum Ask {
    Question { question: String, options: Vec<(String, String)> },
    Permission { action: String, target: String },
}

#[derive(Debug, PartialEq)]
struct Waiting {
    cascade: String,
    trajectory: String,
    step: i64,
    ask: Ask,
}

fn key(k: &str) -> HSTRING {
    HSTRING::from(k)
}

fn string(o: &JsonObject, k: &str) -> Option<String> {
    o.GetNamedString(&key(k)).ok().map(|s| s.to_string())
}

fn array_items(a: &JsonArray) -> Vec<JsonObject> {
    (0..a.Size().unwrap_or(0)).filter_map(|i| a.GetObjectAt(i).ok()).collect()
}

fn busy_runs(text: &str) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    let Some(all) = JsonObject::Parse(&key(text)).ok().and_then(|r| r.GetNamedObject(&key("trajectorySummaries")).ok()) else { return out };
    let Ok(it) = all.First() else { return out };
    while it.HasCurrent().unwrap_or(false) {
        if let (Ok(pair), true) = (it.Current(), true) {
            if let (Ok(id), Some(run)) = (pair.Key(), pair.Value().ok().and_then(|v| v.GetObject().ok())) {
                let idle = string(&run, "status").is_some_and(|s| s.contains("IDLE"));
                let steps = run.GetNamedNumber(&key("stepCount")).unwrap_or(0.0) as i64;
                if !idle && steps > 0 {
                    out.push((id.to_string(), steps));
                }
            }
        }
        if !it.MoveNext().unwrap_or(false) {
            break;
        }
    }
    out
}

fn parse_step(step: &JsonObject) -> Option<Waiting> {
    if !string(step, "status")?.contains("WAITING") {
        return None;
    }
    let from = step.GetNamedObject(&key("metadata")).ok()?.GetNamedObject(&key("sourceTrajectoryStepInfo")).ok()?;
    let (cascade, trajectory, index) = (string(&from, "cascadeId")?, string(&from, "trajectoryId")?, from.GetNamedNumber(&key("stepIndex")).ok()? as i64);
    let wanted = step.GetNamedObject(&key("requestedInteraction")).ok()?;
    let ask = if let Ok(q) = wanted.GetNamedObject(&key("askQuestion")) {
        let questions = array_items(&q.GetNamedArray(&key("questions")).ok()?);
        let [only] = questions.as_slice() else { return None };
        if only.GetNamedBoolean(&key("isMultiSelect")).unwrap_or(false) {
            return None;
        }
        let options: Vec<(String, String)> = array_items(&only.GetNamedArray(&key("options")).ok()?).iter().filter_map(|o| Some((string(o, "id")?, string(o, "text")?))).collect();
        if options.is_empty() || options.len() > 3 {
            return None;
        }
        Ask::Question { question: string(only, "question")?, options }
    } else {
        let resource = wanted.GetNamedObject(&key("permission")).ok()?.GetNamedObject(&key("resource")).ok()?;
        Ask::Permission { action: string(&resource, "action")?, target: string(&resource, "target")? }
    };
    Some(Waiting { cascade, trajectory, step: index, ask })
}

fn parse_waitings(text: &str) -> Vec<Waiting> {
    let Ok(steps) = JsonObject::Parse(&key(text)).and_then(|o| o.GetNamedArray(&key("steps"))) else {
        return Vec::new();
    };
    array_items(&steps).iter().filter_map(parse_step).collect()
}

fn short_label(text: &str) -> String {
    let mut t = text.trim();
    if t.starts_with('(') {
        if let Some((_, rest)) = t.split_once(')') {
            t = rest.trim();
        }
    }
    let t = t.split(':').next().unwrap_or(t).trim();
    t.chars().take(14).collect()
}

fn json_string(value: &str) -> String {
    JsonValue::CreateStringValue(&key(value)).and_then(|v| v.Stringify()).map_or_else(|_| "\"\"".into(), |s| s.to_string())
}

fn answer_body(w: &Waiting, answer: Answer) -> Option<String> {
    let inner = match (&w.ask, answer) {
        (Ask::Permission { .. }, Answer::Allow) => r#""permission":{"allow":true,"scope":"PERMISSION_SCOPE_ONCE"}"#.to_string(),
        (Ask::Permission { .. }, Answer::Deny) => r#""permission":{"allow":false}"#.to_string(),
        (Ask::Question { question, options }, Answer::Choice(i)) => {
            let (id, _) = options.get(i)?;
            format!(r#""askQuestion":{{"responses":[{{"question":{},"selectedOptionIds":[{}]}}]}}"#, json_string(question), json_string(id))
        }
        _ => return None,
    };
    Some(format!(r#"{{"cascadeId":{},"interaction":{{"trajectoryId":{},"stepIndex":{},{inner}}}}}"#, json_string(&w.cascade), json_string(&w.trajectory), w.step))
}

fn waiting_now(server: &usage::LocalServer) -> Option<Vec<Waiting>> {
    let list = server.call("GetAllCascadeTrajectories", "{}")?;
    Some(
        busy_runs(&list)
            .into_iter()
            .filter(|(id, _)| id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
            .flat_map(|(id, steps)| {
                let offset = (steps - 8).max(0);
                server
                    .call("GetCascadeTrajectorySteps", &format!(r#"{{"cascadeId":"{id}","stepOffset":{offset}}}"#))
                    .map(|s| parse_waitings(&s))
                    .unwrap_or_default()
            })
            .collect(),
    )
}

pub fn watch(queue: Arc<Mutex<VecDeque<Pending>>>, cancelled: Arc<Mutex<HashSet<u64>>>, enabled: Arc<AtomicBool>, hwnd: HWND) {
    let target = hwnd.0 as isize;
    crate::system::spawn("antigravity", move || {
        unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
        let seen: Arc<Mutex<HashMap<(String, i64), Option<u64>>>> = Arc::default();
        let mut server: Option<usage::LocalServer> = None;
        let mut had_waiting = false;
        loop {
            if !enabled.load(Ordering::Relaxed) {
                server = None;
                had_waiting = false;
                if let Ok(mut s) = seen.lock() { s.clear(); }
                std::thread::sleep(POLL_DISABLED);
                continue;
            }
            if server.is_none() {
                if !usage::installed(usage::App::Antigravity) {
                    if let Ok(mut s) = seen.lock() { s.clear(); }
                    std::thread::sleep(POLL_ABSENT);
                    continue;
                }
                server = usage::antigravity_server();
                if server.is_none() {
                    if let Ok(mut s) = seen.lock() { s.clear(); }
                    std::thread::sleep(POLL_CLOSED);
                    continue;
                }
            }
            std::thread::sleep(if had_waiting { POLL } else { POLL_IDLE });
            let Some(now) = server.as_ref().and_then(waiting_now) else {
                server = None;
                had_waiting = false;
                continue;
            };
            had_waiting = !now.is_empty();
            if let Ok(mut s) = seen.lock() {
                for (key, id) in s.iter_mut() {
                    if id.is_some() && !now.iter().any(|w| (&w.cascade, w.step) == (&key.0, key.1)) {
                        approve::cancel(&cancelled, target, id.take().unwrap_or(0));
                    }
                }
            }
            for waiting in now {
                let key = (waiting.cascade.clone(), waiting.step);
                if seen.lock().is_ok_and(|s| s.contains_key(&key)) {
                    continue;
                }
                let (title, detail, mut options) = match &waiting.ask {
                    Ask::Question { question, options } => (tr("Câu hỏi", "Question").to_string(), question.clone(), options.iter().map(|(_, text)| short_label(text)).collect::<Vec<_>>()),
                    Ask::Permission { action, target } => (action.clone(), target.clone(), Vec::new()),
                };
                if !options.is_empty() {
                    options.push(tr("Trong app", "In the app").to_string());
                }
                let (id, rx) = approve::enqueue(&queue, target, "Antigravity".into(), title, detail, options);
                if let Ok(mut s) = seen.lock() {
                    s.insert(key.clone(), Some(id));
                }
                let cached = server.clone();
                let seen_reply = seen.clone();
                crate::system::spawn("antigravity-answer", move || {
                    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
                    let answer = rx.recv_timeout(approve::TIMEOUT + Duration::from_secs(5)).unwrap_or(Answer::Ask);
                    if answer == Answer::Busy {
                        if let Ok(mut s) = seen_reply.lock() {
                            s.remove(&key);
                        }
                        return;
                    }
                    if let Some(body) = answer_body(&waiting, answer) {
                        if let Some(srv) = cached.or_else(usage::antigravity_server) {
                            let _ = srv.call("HandleCascadeUserInteraction", &body);
                        }
                    }
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUESTION: &str = r#"{"steps":[{"type":"CORTEX_STEP_TYPE_PLANNER_RESPONSE","status":"CORTEX_STEP_STATUS_DONE"},{"type":"CORTEX_STEP_TYPE_ASK_QUESTION","status":"CORTEX_STEP_STATUS_WAITING","metadata":{"sourceTrajectoryStepInfo":{"trajectoryId":"t-1","stepIndex":2,"cascadeId":"c-1"}},"requestedInteraction":{"askQuestion":{"questions":[{"question":"Cho phép?","options":[{"id":"1","text":"(Recommended) Đồng ý: Cho phép gọi công cụ"},{"id":"2","text":"Từ chối: Không chạy"}]}]}}}]}"#;
    const PERMISSION: &str = r#"{"steps":[{"type":"CORTEX_STEP_TYPE_GENERIC","status":"CORTEX_STEP_STATUS_WAITING","metadata":{"sourceTrajectoryStepInfo":{"trajectoryId":"t-1","stepIndex":7,"cascadeId":"c-1"}},"requestedInteraction":{"permission":{"resource":{"action":"mcp","target":"codebase-memory-mcp/list_projects"}}}}]}"#;

    #[test]
    fn a_waiting_question_and_permission_are_read() {
        let q = parse_waitings(QUESTION).into_iter().next().unwrap();
        assert_eq!((q.cascade.as_str(), q.trajectory.as_str(), q.step), ("c-1", "t-1", 2));
        assert!(matches!(&q.ask, Ask::Question { question, options } if question == "Cho phép?" && options.len() == 2 && options[1].0 == "2"));
        let p = parse_waitings(PERMISSION).into_iter().next().unwrap();
        assert_eq!(p.ask, Ask::Permission { action: "mcp".into(), target: "codebase-memory-mcp/list_projects".into() });
        assert!(parse_waitings(&QUESTION.replace("WAITING", "DONE")).is_empty(), "a step that is done waits for nobody");

        let parallel = r#"{"steps":[{"type":"CORTEX_STEP_TYPE_GENERIC","status":"CORTEX_STEP_STATUS_WAITING","metadata":{"sourceTrajectoryStepInfo":{"trajectoryId":"t-1","stepIndex":7,"cascadeId":"c-1"}},"requestedInteraction":{"permission":{"resource":{"action":"mcp","target":"tool-a"}}}},{"type":"CORTEX_STEP_TYPE_GENERIC","status":"CORTEX_STEP_STATUS_RUNNING"}]}"#;
        let found = parse_waitings(parallel);
        assert_eq!(found.len(), 1, "waiting step followed by a running parallel step is still found");
        assert_eq!(found[0].step, 7);
    }

    #[test]
    fn answers_name_the_run_the_step_and_the_choice() {
        let q = parse_waitings(QUESTION).into_iter().next().unwrap();
        let body = answer_body(&q, Answer::Choice(1)).unwrap();
        assert_eq!(body, r#"{"cascadeId":"c-1","interaction":{"trajectoryId":"t-1","stepIndex":2,"askQuestion":{"responses":[{"question":"Cho phép?","selectedOptionIds":["2"]}]}}}"#);
        assert!(answer_body(&q, Answer::Choice(2)).is_none(), "the app's own button sends nothing");
        assert!(answer_body(&q, Answer::Ask).is_none());
        let p = parse_waitings(PERMISSION).into_iter().next().unwrap();
        assert!(answer_body(&p, Answer::Allow).unwrap().contains(r#""permission":{"allow":true,"scope":"PERMISSION_SCOPE_ONCE"}"#));
        assert!(answer_body(&p, Answer::Deny).unwrap().contains(r#""allow":false"#));
    }

    #[test]
    fn buttons_get_short_labels() {
        assert_eq!(short_label("(Recommended) Đồng ý: Cho phép gọi công cụ get_architecture"), "Đồng ý");
        assert_eq!(short_label("Từ chối: Không chạy công cụ này"), "Từ chối");
        assert_eq!(short_label("Một lựa chọn rất là dài không có dấu hai chấm"), "Một lựa chọn r");
    }

    #[test]
    fn busy_runs_skip_the_idle_ones() {
        let text = r#"{"trajectorySummaries":{"a-1":{"status":"CASCADE_RUN_STATUS_IDLE","stepCount":610},"b-2":{"status":"CASCADE_RUN_STATUS_RUNNING","stepCount":3}}}"#;
        assert_eq!(busy_runs(text), vec![("b-2".to_string(), 3)]);
    }
}
