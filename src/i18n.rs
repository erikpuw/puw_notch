use std::fmt::Display;

mod lang;
mod words;

pub use lang::Lang;

impl Lang {
    pub fn month_first(self) -> bool {
        matches!(self, Lang::Zh | Lang::Ja | Lang::Ko)
    }
}

#[cfg(not(test))]
mod current {
    use super::Lang;
    use std::sync::atomic::{AtomicU8, Ordering};

    static LANG: AtomicU8 = AtomicU8::new(0);

    pub fn set_lang(lang: Lang) {
        LANG.store(lang as u8, Ordering::Relaxed);
    }

    pub fn lang() -> Lang {
        Lang::ALL[LANG.load(Ordering::Relaxed) as usize]
    }
}

#[cfg(test)]
mod current {
    use super::Lang;
    use std::cell::Cell;

    thread_local!(static LANG: Cell<Lang> = const { Cell::new(Lang::Vi) });

    pub fn set_lang(lang: Lang) {
        LANG.set(lang);
    }

    pub fn lang() -> Lang {
        LANG.get()
    }
}

pub use current::{lang, set_lang};

#[cfg(test)]
pub fn preview_lang() -> Lang {
    let picked = std::env::var("PUW_README_LANG").ok().and_then(|t| Lang::from_tag(&t)).unwrap_or_default();
    set_lang(picked);
    picked
}

pub fn tr(vi: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Vi => vi,
        Lang::En => en,
        other => words::find(vi, en, other).unwrap_or(en),
    }
}

pub fn fill(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let slot = rest.find('}').and_then(|end| Some((end, args.get(rest[1..end].parse::<usize>().ok()?)?)));
        match slot {
            Some((end, arg)) => {
                out.push_str(&arg.to_string());
                rest = &rest[end + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn day_month(day: u32, month: u32) -> String {
    let (day, month) = (format!("{day:02}"), format!("{month:02}"));
    if lang().month_first() { format!("{month}/{day}") } else { format!("{day}/{month}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches() {
        assert_eq!(tr("Nhạc", "Music"), "Nhạc");
        let shown: Vec<&str> = Lang::ALL.into_iter().map(|l| { set_lang(l); tr("Nhạc", "Music") }).collect();
        assert_eq!(shown, ["Nhạc", "Music", "音乐", "音楽", "음악", "เพลง", "Música", "Música", "Musik", "Музыка", "Musique"]);
    }

    #[test]
    fn tags_round_trip() {
        assert!(Lang::ALL.into_iter().all(|l| Lang::from_tag(l.tag()) == Some(l)));
        assert_eq!(Lang::from_tag("xx"), None);
    }

    #[test]
    fn templates_put_each_value_in_its_own_place_and_never_read_a_value_as_a_template() {
        assert_eq!(fill("{1} / {0}", &[&"a", &2]), "2 / a");
        assert_eq!(fill("{0} {1}", &[&"{1}", &"b"]), "{1} b");
        assert_eq!(fill("{x} {9} {", &[&1]), "{x} {9} {");
    }

    #[test]
    fn dates_put_the_month_first_in_chinese_japanese_and_korean() {
        let shown = Lang::ALL.map(|l| { set_lang(l); day_month(7, 11) });
        assert_eq!(shown, ["07/11", "07/11", "11/07", "11/07", "11/07", "07/11", "07/11", "07/11", "07/11", "07/11", "07/11"]);
    }
}
