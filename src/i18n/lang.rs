#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    Vi,
    En,
    Zh,
    Ja,
    Ko,
    Th,
    Es,
    Pt,
    De,
    Ru,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 11] = [
        Lang::Vi,
        Lang::En,
        Lang::Zh,
        Lang::Ja,
        Lang::Ko,
        Lang::Th,
        Lang::Es,
        Lang::Pt,
        Lang::De,
        Lang::Ru,
        Lang::Fr,
    ];
    pub const MENU: [Lang; 11] = [
        Lang::Vi,
        Lang::En,
        Lang::Zh,
        Lang::Ko,
        Lang::Ja,
        Lang::Th,
        Lang::Es,
        Lang::Pt,
        Lang::De,
        Lang::Ru,
        Lang::Fr,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::Th => "th",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::De => "de",
            Lang::Ru => "ru",
            Lang::Fr => "fr",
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
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::De => "Deutsch",
            Lang::Ru => "Русский",
            Lang::Fr => "Français",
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
            Lang::Es => w!("es-ES"),
            Lang::Pt => w!("pt-BR"),
            Lang::De => w!("de-DE"),
            Lang::Ru => w!("ru-RU"),
            Lang::Fr => w!("fr-FR"),
        }
    }
}
