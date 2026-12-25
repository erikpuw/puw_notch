#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    Vi,
    En,
    Zh,
    Ja,
    Ko,
    Th,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::Vi, Lang::En, Lang::Zh, Lang::Ja, Lang::Ko, Lang::Th];
    pub const MENU: [Lang; 6] = [Lang::Vi, Lang::En, Lang::Zh, Lang::Ko, Lang::Ja, Lang::Th];

    pub fn tag(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::Th => "th",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.tag() == tag)
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::Vi => "Tiếng Việt",
            Lang::En => "English",
            Lang::Zh => "简体中文",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::Th => "ไทย",
        }
    }

    pub fn locale(self) -> windows::core::PCWSTR {
        use windows::core::w;
        match self {
            Lang::Vi | Lang::En => w!("vi-VN"),
            Lang::Zh => w!("zh-CN"),
            Lang::Ja => w!("ja-JP"),
            Lang::Ko => w!("ko-KR"),
            Lang::Th => w!("th-TH"),
        }
    }
}
