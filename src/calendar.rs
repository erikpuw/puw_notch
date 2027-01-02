use std::f64::consts::PI;

pub fn days_in_month(year: i32, month: u32) -> u32 {
    crate::todo::days_in_month(year as u32, month)
}

pub(crate) fn jd(year: i32, month: u32, day: u32) -> i64 {
    let (y, m, d) = (year as i64, month as i64, day as i64);
    let a = (14 - m) / 12;
    let y = y + 4800 - a;
    let m = m + 12 * a - 3;
    d + (153 * m + 2) / 5 + 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) - 32045
}

pub fn weekday(year: i32, month: u32, day: u32) -> u32 {
    jd(year, month, day).rem_euclid(7) as u32
}

pub fn first_column(year: i32, month: u32) -> u32 {
    weekday(year, month, 1)
}

/// The `(year, month, day, in_current_month)` at grid cell `i` (`0..42`).
pub fn cell_date(year: i32, month: u32, i: usize) -> (i32, u32, u32, bool) {
    let first = first_column(year, month) as i32;
    let days = days_in_month(year, month) as i32;
    let offset = i as i32 - first + 1;
    if offset < 1 {
        let (py, pm) = shift_month(year, month, -1);
        let p_days = days_in_month(py, pm) as i32;
        (py, pm, (p_days + offset) as u32, false)
    } else if offset > days {
        let (ny, nm) = shift_month(year, month, 1);
        (ny, nm, (offset - days) as u32, false)
    } else {
        (year, month, offset as u32, true)
    }
}

pub fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let n = year * 12 + month as i32 - 1 + delta;
    (n.div_euclid(12), n.rem_euclid(12) as u32 + 1)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct CalView {
    pub year: i32,
    pub month: u32,
    pub sel: u32,
    pub today: (i32, u32, u32),
    pub zone: Option<f64>,
    pub lunar_on: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lunar {
    pub day: u32,
    pub month: u32,
    pub leap: bool,
}

fn new_moon(k: i64) -> f64 {
    let k = k as f64;
    let t = k / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let dr = PI / 180.0;
    let s = |deg: f64| (deg * dr).sin();
    let mut jd1 = 2415020.75933 + 29.53058868 * k + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * s(166.56 + 132.87 * t - 0.009173 * t2);
    let m = 359.2242 + 29.10535608 * k - 0.0000333 * t2 - 0.00000347 * t3;
    let mp = 306.0253 + 385.81691806 * k + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * k - 0.0016528 * t2 - 0.00000239 * t3;
    let mut c = (0.1734 - 0.000393 * t) * s(m) + 0.0021 * s(2.0 * m);
    c -= 0.4068 * s(mp);
    c += 0.0161 * s(2.0 * mp);
    c -= 0.0004 * s(3.0 * mp);
    c += 0.0104 * s(2.0 * f);
    c -= 0.0051 * s(m + mp);
    c -= 0.0074 * s(m - mp);
    c += 0.0004 * s(2.0 * f + m);
    c -= 0.0004 * s(2.0 * f - m);
    c -= 0.0006 * s(2.0 * f + mp);
    c += 0.0010 * s(2.0 * f - mp);
    c += 0.0005 * s(2.0 * mp + m);
    let delta_t = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };
    jd1 + c - delta_t
}

fn new_moon_day(k: i64, zone: f64) -> i64 {
    (new_moon(k) + 0.5 + zone / 24.0).floor() as i64
}

fn sun_longitude(jdn: f64, zone: f64) -> i64 {
    let jdn = jdn - 0.5 - zone / 24.0;
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let mut dl = (1.914600 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin();
    dl += (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin() + 0.000290 * (dr * 3.0 * m).sin();
    let l = (l0 + dl) * dr;
    let l = l - PI * 2.0 * (l / (PI * 2.0)).floor();
    (l / PI * 6.0).floor() as i64
}

fn lunar_month_11(year: i32, zone: f64) -> i64 {
    let off = jd(year, 12, 31) - 2415021;
    let k = (off as f64 / 29.530588853).floor() as i64;
    let nm = new_moon_day(k, zone);
    if sun_longitude(nm as f64, zone) >= 9 { new_moon_day(k - 1, zone) } else { nm }
}

fn leap_month_offset(a11: i64, zone: f64) -> i64 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i64;
    let mut i = 1;
    let mut arc = sun_longitude(new_moon_day(k + i, zone) as f64, zone);
    loop {
        let last = arc;
        i += 1;
        arc = sun_longitude(new_moon_day(k + i, zone) as f64, zone);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

pub fn lunar(year: i32, month: u32, day: u32, zone: f64) -> Lunar {
    let day_number = jd(year, month, day);
    let k = ((day_number as f64 - 2415021.076998695) / 29.530588853).floor() as i64;
    let mut month_start = new_moon_day(k + 1, zone);
    if month_start > day_number {
        month_start = new_moon_day(k, zone);
    }
    let mut a11 = lunar_month_11(year, zone);
    let mut b11 = a11;
    if a11 >= month_start {
        a11 = lunar_month_11(year - 1, zone);
    } else {
        b11 = lunar_month_11(year + 1, zone);
    }
    let diff = (month_start - a11) / 29;
    let mut leap = false;
    let mut m = diff + 11;
    if b11 - a11 > 365 {
        let leap_off = leap_month_offset(a11, zone);
        if diff >= leap_off {
            m = diff + 10;
            leap = diff == leap_off;
        }
    }
    if m > 12 {
        m -= 12;
    }
    Lunar { day: (day_number - month_start + 1) as u32, month: m as u32, leap }
}

pub fn lunar_zone(region: &str) -> Option<f64> {
    match region.to_ascii_uppercase().as_str() {
        "VN" => Some(7.0),
        "CN" | "HK" | "MO" | "TW" => Some(8.0),
        "KR" | "KP" => Some(9.0),
        _ => None,
    }
}

pub fn region() -> String {
    let mut buf = [0u16; 16];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultGeoName(&mut buf) };
    if n <= 1 { String::new() } else { String::from_utf16_lossy(&buf[..(n as usize - 1).min(buf.len())]) }
}

use crate::i18n::{fill, lang, tr, Lang};

const LONG_VI: [&str; 7] = ["Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ nhật"];
const LONG_EN: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const LONG_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const LONG_JA: [&str; 7] = ["月曜日", "火曜日", "水曜日", "木曜日", "金曜日", "土曜日", "日曜日"];
const LONG_KO: [&str; 7] = ["월요일", "화요일", "수요일", "목요일", "금요일", "토요일", "일요일"];
const LONG_TH: [&str; 7] = ["วันจันทร์", "วันอังคาร", "วันพุธ", "วันพฤหัสบดี", "วันศุกร์", "วันเสาร์", "วันอาทิตย์"];
const LONG_ES: [&str; 7] = ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"];
const LONG_PT: [&str; 7] = ["Segunda-feira", "Terça-feira", "Quarta-feira", "Quinta-feira", "Sexta-feira", "Sábado", "Domingo"];
const LONG_DE: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
const LONG_RU: [&str; 7] = ["Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота", "Воскресенье"];
const LONG_FR: [&str; 7] = ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"];
const SHORT_VI: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
const SHORT_EN: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const SHORT_ZH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
const SHORT_JA: [&str; 7] = ["月", "火", "水", "木", "金", "土", "日"];
const SHORT_KO: [&str; 7] = ["월", "화", "수", "목", "금", "토", "일"];
const SHORT_TH: [&str; 7] = ["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."];
const SHORT_ES: [&str; 7] = ["Lu", "Ma", "Mi", "Ju", "Vi", "Sá", "Do"];
const SHORT_PT: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
const SHORT_DE: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
const SHORT_RU: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];
const SHORT_FR: [&str; 7] = ["Lu", "Ma", "Me", "Je", "Ve", "Sa", "Di"];
const MONTH_TH: [&str; 12] = ["มกราคม", "กุมภาพันธ์", "มีนาคม", "เมษายน", "พฤษภาคม", "มิถุนายน", "กรกฎาคม", "สิงหาคม", "กันยายน", "ตุลาคม", "พฤศจิกายน", "ธันวาคม"];
const MONTH_EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTH_ES: [&str; 12] = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];
const MONTH_PT: [&str; 12] = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];
const MONTH_DE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const MONTH_RU: [&str; 12] = ["Январь", "Февраль", "Март", "Апрель", "Май", "Июнь", "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"];
const MONTH_FR: [&str; 12] = ["Janvier", "Février", "Mars", "Avril", "Mai", "Juin", "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre"];

pub fn weekday_long(col: u32) -> &'static str {
    let names = match lang() {
        Lang::Vi => LONG_VI,
        Lang::En => LONG_EN,
        Lang::Zh => LONG_ZH,
        Lang::Ja => LONG_JA,
        Lang::Ko => LONG_KO,
        Lang::Th => LONG_TH,
        Lang::Es => LONG_ES,
        Lang::Pt => LONG_PT,
        Lang::De => LONG_DE,
        Lang::Ru => LONG_RU,
        Lang::Fr => LONG_FR,
    };
    names[col as usize % 7]
}

pub fn weekday_short(col: u32) -> &'static str {
    let names = match lang() {
        Lang::Vi => SHORT_VI,
        Lang::En => SHORT_EN,
        Lang::Zh => SHORT_ZH,
        Lang::Ja => SHORT_JA,
        Lang::Ko => SHORT_KO,
        Lang::Th => SHORT_TH,
        Lang::Es => SHORT_ES,
        Lang::Pt => SHORT_PT,
        Lang::De => SHORT_DE,
        Lang::Ru => SHORT_RU,
        Lang::Fr => SHORT_FR,
    };
    names[col as usize % 7]
}

pub fn day_label(year: i32, month: u32, day: u32) -> String {
    fill(tr("{0} {1}/{2}", "{0} {1}/{2}"), &[&weekday_short(weekday(year, month, day)), &day, &month])
}

pub fn month_title(year: i32, month: u32) -> String {
    let index = (month as usize).saturating_sub(1) % 12;
    match lang() {
        Lang::Vi => format!("Tháng {month}, {year}"),
        Lang::En => format!("{} {year}", MONTH_EN[index]),
        Lang::Zh | Lang::Ja => format!("{year}年{month}月"),
        Lang::Ko => format!("{year}년 {month}월"),
        Lang::Th => format!("{} {year}", MONTH_TH[index]),
        Lang::Es => format!("{} {year}", MONTH_ES[index]),
        Lang::Pt => format!("{} {year}", MONTH_PT[index]),
        Lang::De => format!("{} {year}", MONTH_DE[index]),
        Lang::Ru => format!("{} {year}", MONTH_RU[index]),
        Lang::Fr => format!("{} {year}", MONTH_FR[index]),
    }
}

pub fn lunar_title(year: i32, month: u32, zone: f64) -> String {
    let (a, b) = (lunar(year, month, 1, zone), lunar(year, month, days_in_month(year, month), zone));
    let name = |l: Lunar| if l.leap { fill(tr("{0} nhuận", "{0} (leap)"), &[&l.month]) } else { l.month.to_string() };
    let months = if (a.month, a.leap) == (b.month, b.leap) { name(a) } else { format!("{} – {}", name(a), name(b)) };
    fill(tr("Tháng {0} âm lịch", "Lunar month {0}"), &[&months])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_begin_on_monday() {
        assert_eq!(weekday(2026, 11, 7), 5, "Saturday");
        assert_eq!(first_column(2026, 11), 6, "Nov 1 2026 is a Sunday");
        assert_eq!(first_column(2024, 1), 0, "Jan 1 2024 is a Monday");
        assert_eq!(weekday(2000, 2, 29), 1, "a leap day, a Tuesday");
    }

    #[test]
    fn month_lengths_and_steps() {
        assert_eq!((days_in_month(2024, 2), days_in_month(2100, 2), days_in_month(2000, 2), days_in_month(2026, 11)), (29, 28, 29, 30));
        assert_eq!(shift_month(2026, 12, 1), (2027, 1));
        assert_eq!(shift_month(2026, 1, -1), (2025, 12));
        assert_eq!(shift_month(2026, 3, -15), (2024, 12));
    }

    #[test]
    fn lunar_new_year_is_the_first_of_the_first_month() {
        assert_eq!(lunar(2024, 2, 10, 7.0), Lunar { day: 1, month: 1, leap: false });
        assert_eq!(lunar(2025, 1, 29, 7.0), Lunar { day: 1, month: 1, leap: false });
        assert_eq!(lunar(2026, 2, 17, 7.0), Lunar { day: 1, month: 1, leap: false });
        assert_eq!(lunar(2026, 2, 16, 7.0).month, 12, "the eve is in the twelfth month");
    }

    #[test]
    fn lunar_dates_that_are_known() {
        assert_eq!(lunar(2024, 9, 17, 7.0), Lunar { day: 15, month: 8, leap: false });
        assert_eq!(lunar(2025, 10, 6, 7.0), Lunar { day: 15, month: 8, leap: false });
        assert_eq!(lunar(2025, 7, 25, 7.0), Lunar { day: 1, month: 6, leap: true });
        let (a, b) = (lunar(2026, 11, 8, 7.0), lunar(2026, 11, 9, 7.0));
        assert_eq!((b.day, a.day > 28), (1, true));
    }

    #[test]
    fn regions_with_a_lunar_calendar() {
        assert_eq!(lunar_zone("vn"), Some(7.0));
        assert_eq!(lunar_zone("CN"), Some(8.0));
        assert_eq!(lunar_zone("KR"), Some(9.0));
        assert_eq!(lunar_zone("US"), None);
        assert_eq!(lunar_zone(""), None);
    }

    #[test]
    fn titles() {
        let shown = |l: Lang| {
            crate::i18n::set_lang(l);
            [month_title(2026, 11), lunar_title(2026, 11, 7.0), weekday_long(5).to_string(), day_label(2026, 11, 8)]
        };
        assert_eq!(shown(Lang::Vi), ["Tháng 11, 2026", "Tháng 9 – 10 âm lịch", "Thứ Bảy", "CN 8/11"]);
        assert_eq!(shown(Lang::En), ["November 2026", "Lunar month 9 – 10", "Saturday", "Su 8/11"]);
        assert_eq!(shown(Lang::Zh), ["2026年11月", "农历9 – 10月", "星期六", "11/8 周日"]);
        assert_eq!(shown(Lang::Ja), ["2026年11月", "旧暦 9 – 10月", "土曜日", "11/8 (日)"]);
        assert_eq!(shown(Lang::Ko), ["2026년 11월", "음력 9 – 10월", "토요일", "11/8 (일)"]);
        assert_eq!(shown(Lang::Th), ["พฤศจิกายน 2026", "จันทรคติ เดือน 9 – 10", "วันเสาร์", "อา. 8/11"]);
        assert_eq!(shown(Lang::Es), ["Noviembre 2026", "Mes lunar 9 – 10", "Sábado", "Do 8/11"]);
        assert_eq!(shown(Lang::Pt), ["Novembro 2026", "Mês lunar 9 – 10", "Sábado", "Dom 8/11"]);
        assert_eq!(shown(Lang::De), ["November 2026", "Mondmonat 9 – 10", "Samstag", "So 8/11"]);
        assert_eq!(shown(Lang::Ru), ["Ноябрь 2026", "Лунный месяц 9 – 10", "Суббота", "Вс 8/11"]);
        assert_eq!(shown(Lang::Fr), ["Novembre 2026", "Mois lunaire 9 – 10", "Samedi", "Di 8/11"]);
    }

    #[test]
    fn adjacent_month_cells_fill_the_grid() {
        // Nov 1 2026 is a Sunday (index 6); cells 0..6 are Oct 26..31.
        assert_eq!(cell_date(2026, 11, 0), (2026, 10, 26, false));
        assert_eq!(cell_date(2026, 11, 5), (2026, 10, 31, false));
        assert_eq!(cell_date(2026, 11, 6), (2026, 11, 1, true));
        assert_eq!(cell_date(2026, 11, 35), (2026, 11, 30, true));
        assert_eq!(cell_date(2026, 11, 36), (2026, 12, 1, false));
    }
}
