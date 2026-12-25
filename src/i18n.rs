use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Lang { Vi = 0, En = 1, Zh = 2 }

static LANG: AtomicU8 = AtomicU8::new(Lang::Vi as u8);

impl Lang {
    pub fn tag(self) -> &'static str { match self { Self::Vi => "vi", Self::En => "en", Self::Zh => "zh" } }
    pub fn from_tag(tag: &str) -> Option<Self> { match tag.trim() { "vi" => Some(Self::Vi), "en" => Some(Self::En), "zh" => Some(Self::Zh), _ => None } }
    pub fn name(self) -> &'static str { match self { Self::Vi => "Tiếng Việt", Self::En => "English", Self::Zh => "中文" } }
}

pub fn set(lang: Lang) { LANG.store(lang as u8, Ordering::Relaxed); }
pub fn lang() -> Lang { match LANG.load(Ordering::Relaxed) { 1 => Lang::En, 2 => Lang::Zh, _ => Lang::Vi } }
pub fn tr(vi: &'static str, en: &'static str, zh: &'static str) -> &'static str { match lang() { Lang::Vi => vi, Lang::En => en, Lang::Zh => zh } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switches_three_languages() {
        set(Lang::Vi); assert_eq!(tr("Nhạc", "Music", "音乐"), "Nhạc");
        set(Lang::En); assert_eq!(tr("Nhạc", "Music", "音乐"), "Music");
        set(Lang::Zh); assert_eq!(tr("Nhạc", "Music", "音乐"), "音乐");
        set(Lang::Vi);
    }
}
