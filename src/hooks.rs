use std::path::{Path, PathBuf};

use crate::i18n::tr;
use crate::jsonedit::{parse, pretty, J};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hook {
    ClaudeApprove,
    ClaudeLimits,
    Codex,
    Antigravity,
}

pub const ALL: [Hook; 4] = [Hook::ClaudeApprove, Hook::ClaudeLimits, Hook::Codex, Hook::Antigravity];

const APPROVE_SCRIPT: &[u8] = include_bytes!("../tools/puw-notch-approve.ps1");
const STATUS_SCRIPT: &[u8] = include_bytes!("../tools/puw-notch-statusline.ps1");
const APPROVE_NAME: &str = "puw-notch-approve";
const STATUS_NAME: &str = "puw-notch-statusline";
const ANTIGRAVITY_KEY: &str = "puw-notch-approve";
const BACKUP_EXT: &str = "puw-notch.bak";

pub struct Env {
    home: PathBuf,
    scripts: PathBuf,
}

impl Env {
    pub fn real() -> Option<Env> {
        Some(Env { home: PathBuf::from(std::env::var_os("USERPROFILE")?), scripts: PathBuf::from(std::env::var_os("APPDATA")?).join("PuwNotch").join("hooks") })
    }

    fn file(&self, hook: Hook) -> PathBuf {
        match hook {
            Hook::ClaudeApprove | Hook::ClaudeLimits => self.home.join(".claude").join("settings.json"),
            Hook::Codex => self.home.join(".codex").join("hooks.json"),
            Hook::Antigravity => self.home.join(".gemini").join("config").join("hooks.json"),
        }
    }

    fn app_dir(&self, hook: Hook) -> PathBuf {
        self.home.join(match hook {
            Hook::ClaudeApprove | Hook::ClaudeLimits => ".claude",
            Hook::Codex => ".codex",
            Hook::Antigravity => ".gemini",
        })
    }

    fn command(&self, script: &str, app: Option<&str>) -> String {
        let path = self.scripts.join(format!("{script}.ps1")).to_string_lossy().replace('\\', "/");
        format!("powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{path}\"{}", app.map(|a| format!(" -App {a}")).unwrap_or_default())
    }
}

pub fn app_name(hook: Hook) -> &'static str {
    match hook {
        Hook::ClaudeApprove | Hook::ClaudeLimits => "Claude Code",
        Hook::Codex => "Codex",
        Hook::Antigravity => "Antigravity",
    }
}

pub fn is_on(env: &Env, hook: Hook) -> bool {
    let Ok(Some(root)) = read(&env.file(hook)) else { return false };
    match hook {
        Hook::ClaudeApprove | Hook::Codex => permission_groups(&root).iter().any(|group| group_has_ours(group)),
        Hook::ClaudeLimits => root.get("statusLine").and_then(|s| s.get("command")).and_then(J::str).is_some_and(|c| c.contains(STATUS_NAME)),
        Hook::Antigravity => root.get(ANTIGRAVITY_KEY).is_some(),
    }
}

pub fn set(env: &Env, hook: Hook, on: bool) -> Result<(), String> {
    if on && !env.app_dir(hook).is_dir() {
        return Err(tr("chưa cài trên máy này (không thấy thư mục cấu hình)", "does not seem to be installed here (no config folder)").to_string());
    }
    if !on && !env.file(hook).exists() {
        return Ok(());
    }
    if on {
        write_scripts(env)?;
    }
    edit(&env.file(hook), |root| {
        match hook {
            Hook::ClaudeApprove => permission_hook(root, on, group(Some("*"), &env.command(APPROVE_NAME, None), true)),
            Hook::Codex => permission_hook(root, on, group(None, &env.command(APPROVE_NAME, Some("Codex")), false)),
            Hook::ClaudeLimits => status_line(root, on, &env.command(STATUS_NAME, None))?,
            Hook::Antigravity => antigravity(root, on, &env.command(APPROVE_NAME, Some("Antigravity"))),
        }
        Ok(())
    })
}

fn write_scripts(env: &Env) -> Result<(), String> {
    std::fs::create_dir_all(&env.scripts).map_err(|e| format!("{}: {e}", tr("Không tạo được thư mục script", "Could not create the script folder")))?;
    for (name, bytes) in [(APPROVE_NAME, APPROVE_SCRIPT), (STATUS_NAME, STATUS_SCRIPT)] {
        std::fs::write(env.scripts.join(format!("{name}.ps1")), bytes).map_err(|e| format!("{}: {e}", tr("Không ghi được script", "Could not write the script")))?;
    }
    Ok(())
}

fn read(path: &Path) -> Result<Option<J>, String> {
    match std::fs::read(path) {
        Ok(bytes) => {
            let text = String::from_utf8(bytes).map_err(|_| format!("{} {}", path.display(), tr("không phải UTF-8", "is not UTF-8")))?;
            match parse(&text) {
                Ok(root @ J::Obj(_)) => Ok(Some(root)),
                Ok(_) => Err(format!("{} {}", path.display(), tr("không phải một đối tượng JSON", "is not a JSON object"))),
                Err(e) => Err(format!("{} {} ({e})", path.display(), tr("không đọc được như JSON", "is not plain JSON"))),
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn edit(path: &Path, change: impl FnOnce(&mut J) -> Result<(), String>) -> Result<(), String> {
    let existing = read(path)?;
    let had_file = existing.is_some();
    let mut root = existing.unwrap_or(J::Obj(Vec::new()));
    let before = root.clone();
    change(&mut root)?;
    if root == before && had_file {
        return Ok(());
    }
    let fail = |what: &str, e: std::io::Error| format!("{what} {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| fail(tr("Không tạo được", "Could not create"), e))?;
    }
    let backup = path.with_extension(format!("{}.{BACKUP_EXT}", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    if had_file && !backup.exists() {
        std::fs::copy(path, &backup).map_err(|e| fail(tr("Không sao lưu được", "Could not back up"), e))?;
    }
    let temp = path.with_extension("puw-notch.tmp");
    std::fs::write(&temp, pretty(&root)).map_err(|e| fail(tr("Không ghi được", "Could not write"), e))?;
    std::fs::rename(&temp, path).map_err(|e| fail(tr("Không thay được", "Could not replace"), e))
}

fn group(matcher: Option<&str>, command: &str, timeout: bool) -> J {
    let mut entry = vec![("type".to_string(), J::Str("command".into())), ("command".to_string(), J::Str(command.into()))];
    if timeout {
        entry.push(("timeout".to_string(), J::Num("60".into())));
    }
    let mut group = Vec::new();
    if let Some(m) = matcher {
        group.push(("matcher".to_string(), J::Str(m.into())));
    }
    group.push(("hooks".to_string(), J::Arr(vec![J::Obj(entry)])));
    J::Obj(group)
}

fn permission_groups(root: &J) -> &[J] {
    match root.get("hooks").and_then(|h| h.get("PermissionRequest")) {
        Some(J::Arr(groups)) => groups,
        _ => &[],
    }
}

fn is_ours(entry: &J) -> bool {
    entry.get("command").and_then(J::str).is_some_and(|c| c.contains(APPROVE_NAME))
}

fn group_has_ours(group: &J) -> bool {
    matches!(group.get("hooks"), Some(J::Arr(entries)) if entries.iter().any(is_ours))
}

fn permission_hook(root: &mut J, on: bool, new_group: J) {
    if on {
        if root.get("hooks").is_none() {
            root.set("hooks", J::Obj(Vec::new()));
        }
        let Some(hooks) = root.get_mut("hooks") else { return };
        if !matches!(hooks.get("PermissionRequest"), Some(J::Arr(_))) {
            hooks.set("PermissionRequest", J::Arr(Vec::new()));
        }
        if let Some(J::Arr(groups)) = hooks.get_mut("PermissionRequest") {
            if !groups.iter().any(group_has_ours) {
                groups.push(new_group);
            }
        }
        return;
    }
    if let Some(hooks) = root.get_mut("hooks") {
        if let Some(J::Arr(groups)) = hooks.get_mut("PermissionRequest") {
            for group in groups.iter_mut() {
                if let Some(J::Arr(entries)) = group.get_mut("hooks") {
                    entries.retain(|e| !is_ours(e));
                }
            }
            groups.retain(|g| !matches!(g.get("hooks"), Some(J::Arr(e)) if e.is_empty()));
        }
        if hooks.get("PermissionRequest").is_some_and(J::is_empty_container) {
            hooks.remove("PermissionRequest");
        }
    }
    if root.get("hooks").is_some_and(J::is_empty_container) {
        root.remove("hooks");
    }
}

fn status_line(root: &mut J, on: bool, command: &str) -> Result<(), String> {
    let existing = root.get("statusLine").map(|s| s.get("command").and_then(J::str).unwrap_or("").to_string());
    let ours = existing.as_deref().is_some_and(|c| c.contains(STATUS_NAME));
    if on {
        if existing.is_some() && !ours {
            return Err(tr("đã có một statusLine khác; gỡ nó trước để tránh ghi đè", "already has a different statusLine; remove it first so it is not overwritten").into());
        }
        root.set("statusLine", J::Obj(vec![("type".to_string(), J::Str("command".into())), ("command".to_string(), J::Str(command.into()))]));
    } else if ours {
        root.remove("statusLine");
    }
    Ok(())
}

fn antigravity(root: &mut J, on: bool, command: &str) {
    if on {
        if root.get(ANTIGRAVITY_KEY).is_none() {
            let entry = J::Obj(vec![
                ("type".to_string(), J::Str("command".into())),
                ("command".to_string(), J::Str(command.into())),
                ("timeout".to_string(), J::Num("60".into())),
            ]);
            let item = J::Obj(vec![("matcher".to_string(), J::Str("run_command".into())), ("hooks".to_string(), J::Arr(vec![entry]))]);
            root.set(ANTIGRAVITY_KEY, J::Obj(vec![("PreToolUse".to_string(), J::Arr(vec![item]))]));
        }
    } else {
        root.remove(ANTIGRAVITY_KEY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(name: &str) -> Env {
        let root = std::env::temp_dir().join(format!("puw-notch-hooks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in [".claude", ".codex", ".gemini"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        Env { scripts: root.join("scripts"), home: root }
    }

    fn text(env: &Env, hook: Hook) -> String {
        std::fs::read_to_string(env.file(hook)).unwrap()
    }

    #[test]
    fn claude_approval_is_added_without_touching_other_hooks_and_removed_cleanly() {
        let env = sandbox("claude");
        let original = r#"{"model": "opus", "hooks": {"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "mine.ps1"}]}], "Stop": []}}"#;
        std::fs::write(env.file(Hook::ClaudeApprove), original).unwrap();
        assert!(!is_on(&env, Hook::ClaudeApprove));
        set(&env, Hook::ClaudeApprove, true).unwrap();
        assert!(is_on(&env, Hook::ClaudeApprove));
        let after = text(&env, Hook::ClaudeApprove);
        assert!(after.contains("mine.ps1") && after.contains("\"Stop\"") && after.contains("puw-notch-approve.ps1"), "{after}");
        assert!(env.scripts.join("puw-notch-approve.ps1").exists() && env.scripts.join("puw-notch-statusline.ps1").exists(), "the scripts are written");
        set(&env, Hook::ClaudeApprove, true).unwrap();
        assert_eq!(text(&env, Hook::ClaudeApprove), after, "turning it on twice changes nothing");
        set(&env, Hook::ClaudeApprove, false).unwrap();
        assert!(!is_on(&env, Hook::ClaudeApprove));
        assert_eq!(parse(&text(&env, Hook::ClaudeApprove)).unwrap(), parse(original).unwrap(), "off restores exactly what was there");
    }

    #[test]
    fn the_first_backup_keeps_the_original_file() {
        let env = sandbox("backup");
        std::fs::write(env.file(Hook::ClaudeApprove), "{\"keep\": 1}").unwrap();
        set(&env, Hook::ClaudeApprove, true).unwrap();
        set(&env, Hook::ClaudeApprove, false).unwrap();
        set(&env, Hook::ClaudeApprove, true).unwrap();
        let backup = env.file(Hook::ClaudeApprove).with_extension("json.puw-notch.bak");
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "{\"keep\": 1}");
    }

    #[test]
    fn a_file_that_is_not_plain_json_is_reported_and_left_alone() {
        let env = sandbox("broken");
        std::fs::write(env.file(Hook::Codex), "// note\n{}").unwrap();
        let error = set(&env, Hook::Codex, true).unwrap_err();
        assert!(error.contains("hooks.json"), "{error}");
        assert_eq!(text(&env, Hook::Codex), "// note\n{}", "the user's file is untouched");
    }

    #[test]
    fn an_app_that_is_not_installed_is_reported() {
        let env = sandbox("missing");
        std::fs::remove_dir_all(env.app_dir(Hook::Antigravity)).unwrap();
        assert!(set(&env, Hook::Antigravity, true).is_err());
        assert!(!env.file(Hook::Antigravity).exists(), "nothing is created for an app that is not there");
        assert!(set(&env, Hook::Antigravity, false).is_ok(), "off with nothing to remove is fine");
    }

    #[test]
    fn codex_and_antigravity_use_their_own_layouts() {
        let env = sandbox("others");
        set(&env, Hook::Codex, true).unwrap();
        assert!(is_on(&env, Hook::Codex) && text(&env, Hook::Codex).contains("-App Codex") && !text(&env, Hook::Codex).contains("matcher"));
        set(&env, Hook::Antigravity, true).unwrap();
        let grav = text(&env, Hook::Antigravity);
        assert!(is_on(&env, Hook::Antigravity) && grav.contains("PreToolUse") && grav.contains("run_command") && grav.contains("-App Antigravity"), "{grav}");
        set(&env, Hook::Antigravity, false).unwrap();
        assert!(!is_on(&env, Hook::Antigravity) && !text(&env, Hook::Antigravity).contains("puw-notch"));
    }

    #[test]
    fn the_limits_hook_never_overwrites_a_status_line_the_user_already_has() {
        let env = sandbox("status");
        std::fs::write(env.file(Hook::ClaudeLimits), r#"{"statusLine": {"type": "command", "command": "other.ps1"}}"#).unwrap();
        assert!(set(&env, Hook::ClaudeLimits, true).is_err());
        assert!(text(&env, Hook::ClaudeLimits).contains("other.ps1") && !is_on(&env, Hook::ClaudeLimits));
        set(&env, Hook::ClaudeLimits, false).unwrap();
        assert!(text(&env, Hook::ClaudeLimits).contains("other.ps1"), "off leaves a status line that is not ours");
        std::fs::write(env.file(Hook::ClaudeLimits), "{}").unwrap();
        set(&env, Hook::ClaudeLimits, true).unwrap();
        assert!(is_on(&env, Hook::ClaudeLimits));
        set(&env, Hook::ClaudeLimits, false).unwrap();
        assert!(!is_on(&env, Hook::ClaudeLimits));
    }

    #[test]
    fn the_command_quotes_the_script_path_so_a_user_name_with_a_space_works() {
        let env = Env { home: PathBuf::from("C:/Users/An Nguyen"), scripts: PathBuf::from("C:\\Users\\An Nguyen\\AppData\\Roaming\\PuwNotch\\hooks") };
        let command = env.command(APPROVE_NAME, Some("Codex"));
        assert_eq!(command, "powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"C:/Users/An Nguyen/AppData/Roaming/PuwNotch/hooks/puw-notch-approve.ps1\" -App Codex");
    }
}
