use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Data::Json::JsonObject;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::i18n::{lang, tr, Lang};
use crate::music::{http_get, url_encode};

pub const WM_WEATHER: u32 = WM_APP + 9;

const REFRESH: Duration = Duration::from_secs(30 * 60);
const MIN_GAP: Duration = Duration::from_secs(2 * 60);
const RETRY: Duration = REFRESH;

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    C,
    F,
}

impl Unit {
    pub fn automatic() -> Unit {
        if crate::system::us_measurement() { Unit::F } else { Unit::C }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Unit::C => "°C",
            Unit::F => "°F",
        }
    }

    pub fn number(self, celsius: f32) -> String {
        let v = match self {
            Unit::C => celsius,
            Unit::F => celsius * 1.8 + 32.0,
        };
        let n = v.round() as i32;
        if n < 0 { format!("\u{2212}{}", -n) } else { n.to_string() }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Unit::C => "c",
            Unit::F => "f",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Unit> {
        match tag.trim() {
            "c" => Some(Unit::C),
            "f" => Some(Unit::F),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub temp: f32,
    pub feels: f32,
    pub humidity: f32,
    pub wind: f32,
    pub sky: Sky,
    pub day: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub rise: u16,
    pub set: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SunPos {
    Dawn,
    Day(f32),
    Dusk,
}

impl Sun {
    pub fn pos(self, minute: u32) -> SunPos {
        let (rise, set) = (self.rise as u32, self.set as u32);
        if minute < rise {
            SunPos::Dawn
        } else if minute >= set {
            SunPos::Dusk
        } else {
            SunPos::Day((minute - rise) as f32 / (set - rise) as f32)
        }
    }

    pub fn night_progress(self, minute: u32) -> f32 {
        let (rise, set) = (self.rise as u32, self.set as u32);
        let night = (1440 + rise).saturating_sub(set).max(1);
        let since = if minute >= set { minute - set } else { minute + 1440 - set };
        (since as f32 / night as f32).clamp(0.0, 1.0)
    }

    pub fn daylight_left(self, minute: u32) -> u32 {
        (self.set as u32).saturating_sub(minute)
    }

    pub fn dark_left(self, minute: u32) -> u32 {
        (self.rise as u32 + 1440).saturating_sub(minute) % 1440
    }
}

pub fn parse_clock(stamp: &str) -> Option<u16> {
    let (h, m) = stamp.get(11..16)?.split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hour {
    pub hour: u8,
    pub temp: f32,
    pub rain: u8,
    pub wind: f32,
    pub sky: Sky,
    pub day: bool,
}

const RAIN_LIKELY: u8 = 50;
const WIND_STRONG: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outlook {
    pub rain: Option<Hour>,
    pub high: Option<Hour>,
    pub wind: Option<Hour>,
}

pub fn outlook(hours: &[Hour]) -> Outlook {
    Outlook {
        rain: hours.iter().find(|h| h.rain >= RAIN_LIKELY).copied(),
        high: hours.iter().filter(|h| h.day).max_by(|a, b| a.temp.total_cmp(&b.temp)).copied(),
        wind: hours.iter().filter(|h| h.wind >= WIND_STRONG).max_by(|a, b| a.wind.total_cmp(&b.wind)).copied(),
    }
}

pub const STALE_MIN: i64 = 90;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub place: Option<Place>,
    pub now: Option<Now>,
    pub hours: Vec<Hour>,
    pub sun: Option<Sun>,
    pub updated: Option<u64>,
    pub looking: bool,
    pub not_found: Option<String>,
}

impl State {
    pub fn is_stale(&self, now: u64) -> bool {
        self.updated.is_some_and(|u| crate::todo::minutes(now) - crate::todo::minutes(u) > STALE_MIN)
    }
}

enum Job {
    Find(String),
    Refresh,
}

pub struct Weather {
    state: Arc<Mutex<State>>,
    jobs: Sender<Job>,
}

impl Weather {
    pub fn start(hwnd: HWND, place: Option<Place>) -> Self {
        let state = Arc::new(Mutex::new(State { place, ..State::default() }));
        let (jobs, rx) = channel();
        let (shared, target) = (state.clone(), hwnd.0 as isize);
        crate::system::spawn("weather", move || {
            unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
            let notify = || unsafe { let _ = PostMessageW(Some(HWND(target as _)), WM_WEATHER, WPARAM(0), LPARAM(0)); };
            let mut last: Option<Instant> = None;
            let mut gap = MIN_GAP;
            let mut job = Some(Job::Refresh);
            let mut wait = REFRESH;
            loop {
                match job.take() {
                    Some(Job::Find(city)) => {
                        let found = find_place(&city);
                        if let Ok(mut s) = shared.lock() {
                            s.looking = false;
                            match found.clone() {
                                Some(p) => {
                                    (s.place, s.now, s.hours, s.updated, s.not_found) = (Some(p), None, Vec::new(), None, None);
                                    s.sun = None;
                                }
                                None => s.not_found = Some(city),
                            }
                        }
                        notify();
                        if found.is_some() {
                            last = None;
                            job = Some(Job::Refresh);
                            continue;
                        }
                    }
                    Some(Job::Refresh) if !crate::render::page_shown(crate::render::Page::Weather) => wait = REFRESH,
                    Some(Job::Refresh) if last.is_none_or(|t| t.elapsed() >= gap) => {
                        let place = shared.lock().ok().and_then(|s| s.place.clone());
                        wait = REFRESH;
                        if let Some(p) = place {
                            last = Some(Instant::now());
                            match current(&p) {
                                Some((now, hours, sun)) => {
                                    gap = MIN_GAP;
                                    if let Ok(mut s) = shared.lock() {
                                        if s.place.as_ref() == Some(&p) {
                                            (s.now, s.hours, s.sun, s.updated) = (Some(now), hours, sun, Some(crate::system::now_stamp()));
                                        }
                                    }
                                    notify();
                                }
                                None => (wait, gap) = (RETRY, REFRESH),
                            }
                        }
                    }
                    _ => {}
                }
                job = match rx.recv_timeout(wait) {
                    Ok(j) => Some(j),
                    Err(RecvTimeoutError::Timeout) => {
                        last = None;
                        Some(Job::Refresh)
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                };
            }
        });
        Weather { state, jobs }
    }

    pub fn find(&self, city: &str) {
        let city = city.trim();
        if city.is_empty() {
            return;
        }
        if let Ok(mut s) = self.state.lock() {
            (s.looking, s.not_found) = (true, None);
        }
        let _ = self.jobs.send(Job::Find(city.to_string()));
    }

    pub fn clear(&self) {
        if let Ok(mut s) = self.state.lock() {
            *s = State::default();
        }
    }

    pub fn refresh(&self) {
        let _ = self.jobs.send(Job::Refresh);
    }

    pub fn snapshot(&self) -> State {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

pub fn strip_marks(s: &str) -> String {
    const GROUPS: [(&str, char); 12] = [
        ("àáạảãâầấậẩẫăằắặẳẵ", 'a'), ("ÀÁẠẢÃÂẦẤẬẨẪĂẰẮẶẲẴ", 'A'),
        ("èéẹẻẽêềếệểễ", 'e'), ("ÈÉẸẺẼÊỀẾỆỂỄ", 'E'),
        ("ìíịỉĩ", 'i'), ("ÌÍỊỈĨ", 'I'),
        ("òóọỏõôồốộổỗơờớợởỡ", 'o'), ("ÒÓỌỎÕÔỒỐỘỔỖƠỜỚỢỞỠ", 'O'),
        ("ùúụủũưừứựửữ", 'u'), ("ÙÚỤỦŨƯỪỨỰỬỮ", 'U'),
        ("ỳýỵỷỹ", 'y'), ("ỲÝỴỶỸ", 'Y'),
    ];
    s.chars()
        .map(|c| match c {
            'đ' => 'd',
            'Đ' | 'Ð' => 'D',
            _ => GROUPS.iter().find(|(set, _)| set.contains(c)).map_or(c, |&(_, plain)| plain),
        })
        .collect()
}

pub fn query_name(typed: &str) -> String {
    let plain = strip_marks(typed).replace(['.', ','], " ");
    let mut words: Vec<&str> = plain.split_whitespace().collect();
    let lower = |w: &str| w.to_lowercase();
    loop {
        match words.iter().map(|w| lower(w)).collect::<Vec<_>>().as_slice() {
            [a, b, ..] if a == "thanh" && b == "pho" => drop(words.drain(..2)),
            [a, ..] if a == "tp" || a == "tinh" => drop(words.remove(0)),
            [.., a, b] if a == "viet" && b == "nam" => drop(words.drain(words.len() - 2..)),
            [.., a] if a == "vietnam" => drop(words.pop()),
            _ => break,
        }
    }
    let name = words.join(" ");
    match name.to_lowercase().replace(' ', "").as_str() {
        "hcm" | "tphcm" | "hcmc" | "saigon" | "hochiminhcity" => "Ho Chi Minh".to_string(),
        "hn" => "Ha Noi".to_string(),
        _ => name,
    }
}

fn fetch(url: &str) -> Option<String> {
    match wininet_get(url) {
        Ok(body) => Some(body),
        Err(true) => None,
        Err(false) => http_get(url),
    }
}

fn wininet_get(url: &str) -> Result<String, bool> {
    use std::ffi::c_void;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Networking::WinInet::*;
    const MAX: usize = 256 * 1024;
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { let _ = InternetCloseHandle(self.0); }
        }
    }
    unsafe {
        let session = InternetOpenW(w!("PUW-Notch/1.0 (Windows)"), INTERNET_OPEN_TYPE_PRECONFIG.0, PCWSTR::null(), PCWSTR::null(), 0);
        if session.is_null() {
            return Err(false);
        }
        let session = Handle(session);
        let timeout = 15_000u32.to_ne_bytes();
        for option in [INTERNET_OPTION_CONNECT_TIMEOUT, INTERNET_OPTION_RECEIVE_TIMEOUT] {
            let _ = InternetSetOptionW(Some(session.0), option, Some(timeout.as_ptr() as *const c_void), timeout.len() as u32);
        }
        let flags = INTERNET_FLAG_SECURE | INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_UI | INTERNET_FLAG_NO_COOKIES;
        let wide: Vec<u16> = url.encode_utf16().chain([0]).collect();
        let request = InternetOpenUrlW(session.0, PCWSTR(wide.as_ptr()), None, flags, None);
        if request.is_null() {
            return Err(false);
        }
        let request = Handle(request);
        let (mut status, mut size) = (0u32, 4u32);
        HttpQueryInfoW(request.0, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, Some(&mut status as *mut u32 as *mut c_void), &mut size, None).map_err(|_| false)?;
        if status != 200 {
            return Err(true);
        }
        let mut body = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            let mut read = 0u32;
            InternetReadFile(request.0, chunk.as_mut_ptr() as *mut c_void, chunk.len() as u32, &mut read).map_err(|_| false)?;
            if read == 0 || body.len() + read as usize > MAX {
                break;
            }
            body.extend_from_slice(&chunk[..read as usize]);
        }
        String::from_utf8(body).map_err(|_| true)
    }
}

pub fn sky(code: u32) -> Sky {
    match code {
        0 | 1 => Sky::Clear,
        2 => Sky::PartlyCloudy,
        3 => Sky::Cloudy,
        45 | 48 => Sky::Fog,
        71..=77 | 85 | 86 => Sky::Snow,
        95..=99 => Sky::Storm,
        _ if code >= 51 => Sky::Rain,
        _ => Sky::Cloudy,
    }
}

pub fn describe(sky: Sky) -> &'static str {
    match sky {
        Sky::Clear => tr("Trời quang", "Clear"),
        Sky::PartlyCloudy => tr("Ít mây", "Partly cloudy"),
        Sky::Cloudy => tr("Nhiều mây", "Cloudy"),
        Sky::Fog => tr("Sương mù", "Fog"),
        Sky::Rain => tr("Có mưa", "Rain"),
        Sky::Snow => tr("Tuyết", "Snow"),
        Sky::Storm => tr("Có giông", "Storm"),
    }
}

pub fn tints(sky: Sky, day: bool) -> ((f32, f32, f32), (f32, f32, f32)) {
    const SUN: (f32, f32, f32) = (1.0, 0.8, 0.25);
    const MOON: (f32, f32, f32) = (0.78, 0.84, 1.0);
    const CLOUD: (f32, f32, f32) = (0.82, 0.85, 0.92);
    match sky {
        Sky::Clear if day => (SUN, SUN),
        Sky::Clear => (MOON, MOON),
        Sky::PartlyCloudy if day => (CLOUD, SUN),
        Sky::PartlyCloudy => (CLOUD, MOON),
        Sky::Cloudy => (CLOUD, CLOUD),
        Sky::Fog => (CLOUD, (0.62, 0.66, 0.74)),
        Sky::Rain => (CLOUD, (0.4, 0.7, 1.0)),
        Sky::Snow => (CLOUD, (0.88, 0.95, 1.0)),
        Sky::Storm => ((0.58, 0.64, 0.76), (1.0, 0.85, 0.2)),
    }
}

fn find_place(typed: &str) -> Option<Place> {
    let name = query_name(typed);
    if name.is_empty() {
        return None;
    }
    let (tag, home) = match lang() {
        Lang::Vi | Lang::En => ("vi", "VN"),
        Lang::Zh => ("zh", "CN"),
        Lang::Ja => ("ja", "JP"),
        Lang::Ko => ("ko", "KR"),
        Lang::Th => ("th", "TH"),
        Lang::Es => ("es", "ES"),
        Lang::Pt => ("pt", "BR"),
        Lang::De => ("de", "DE"),
        Lang::Ru => ("ru", "RU"),
        Lang::Fr => ("fr", "FR"),
    };
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language={tag}&format=json", url_encode(&name));
    let body = JsonObject::Parse(&HSTRING::from(fetch(&url)?)).ok()?;
    let results = body.GetNamedArray(&HSTRING::from("results")).ok()?;
    let places: Vec<(Place, bool)> = (0..results.Size().unwrap_or(0))
        .filter_map(|i| results.GetObjectAt(i).ok())
        .filter_map(|o| {
            let text = |k: &str| o.GetNamedString(&HSTRING::from(k)).ok().map(|s| s.to_string());
            let num = |k: &str| o.GetNamedNumber(&HSTRING::from(k)).ok();
            let place = Place { name: text("name")?, lat: num("latitude")?, lon: num("longitude")? };
            Some((place, text("country_code").as_deref() == Some(home)))
        })
        .collect();
    let pick = places.iter().position(|(_, at_home)| *at_home).unwrap_or(0);
    places.into_iter().nth(pick).map(|(p, _)| p)
}

fn current(p: &Place) -> Option<(Now, Vec<Hour>, Option<Sun>)> {
    open_meteo(p).or_else(|| {
        crate::system::log("weather: open-meteo gave nothing, asking wttr.in");
        let url = format!("https://wttr.in/{:.4},{:.4}?format=j1", p.lat, p.lon);
        let body = JsonObject::Parse(&HSTRING::from(fetch(&url)?)).ok()?;
        from_wttr(&body, (crate::system::now_stamp() % 10_000 / 100) as u8)
    })
}

fn parse_ampm(text: &str) -> Option<u16> {
    let (clock, half) = text.trim().split_once(' ')?;
    let (h, m) = clock.split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    if !(1..=12).contains(&h) || m >= 60 {
        return None;
    }
    let h = match half {
        "AM" => h % 12,
        "PM" => h % 12 + 12,
        _ => return None,
    };
    Some(h * 60 + m)
}

fn wttr_sky(code: u16) -> Sky {
    match code {
        113 => Sky::Clear,
        116 => Sky::PartlyCloudy,
        143 | 248 | 260 => Sky::Fog,
        200 | 386 | 389 | 392 | 395 => Sky::Storm,
        179 | 227 | 230 | 323 | 326 | 329 | 332 | 335 | 338 | 350 | 368 | 371 | 374 | 377 => Sky::Snow,
        176 | 182 | 185 | 263 | 266 | 281 | 284 | 293..=320 | 353..=365 => Sky::Rain,
        _ => Sky::Cloudy,
    }
}

fn from_wttr(body: &JsonObject, now_hour: u8) -> Option<(Now, Vec<Hour>, Option<Sun>)> {
    let field = |o: &JsonObject, k: &str| -> Option<f32> { o.GetNamedString(&HSTRING::from(k)).ok()?.to_string().trim().parse().ok() };
    let c = body.GetNamedArray(&HSTRING::from("current_condition")).ok()?.GetObjectAt(0).ok()?;
    let days = body.GetNamedArray(&HSTRING::from("weather")).ok()?;
    let sun = days.GetObjectAt(0).ok().and_then(|d| {
        let a = d.GetNamedArray(&HSTRING::from("astronomy")).ok()?.GetObjectAt(0).ok()?;
        let clock = |k: &str| parse_ampm(&a.GetNamedString(&HSTRING::from(k)).ok()?.to_string());
        let (rise, set) = (clock("sunrise")?, clock("sunset")?);
        (rise < set).then_some(Sun { rise, set })
    });
    let is_day = |hour: u32| sun.map_or((6..18).contains(&hour), |s| (s.rise as u32..s.set as u32).contains(&(hour * 60)));
    let now = Now {
        temp: field(&c, "temp_C")?,
        feels: field(&c, "FeelsLikeC")?,
        humidity: field(&c, "humidity")?,
        wind: field(&c, "windspeedKmph")?,
        sky: wttr_sky(field(&c, "weatherCode")? as u16),
        day: is_day(now_hour as u32),
    };
    let slots: Vec<(f32, u8, f32, Sky)> = (0..days.Size().unwrap_or(0))
        .filter_map(|i| days.GetObjectAt(i).ok()?.GetNamedArray(&HSTRING::from("hourly")).ok())
        .flat_map(|hours| (0..hours.Size().unwrap_or(0)).filter_map(move |i| hours.GetObjectAt(i).ok()).collect::<Vec<_>>())
        .map(|h| Some((field(&h, "tempC")?, field(&h, "chanceofrain").unwrap_or(0.0) as u8, field(&h, "windspeedKmph")?, wttr_sky(field(&h, "weatherCode")? as u16))))
        .collect::<Option<_>>()
        .unwrap_or_default();
    let hours = (0..24u32).map_while(|k| {
        let at = now_hour as u32 + k;
        let (slot, frac) = ((at / 3) as usize, (at % 3) as f32 / 3.0);
        let (temp, rain, wind, sky) = *slots.get(slot)?;
        let next = slots.get(slot + 1).map_or(temp, |s| s.0);
        Some(Hour { hour: (at % 24) as u8, temp: temp + (next - temp) * frac, rain, wind, sky, day: is_day(at % 24) })
    }).collect();
    Some((now, hours, sun))
}

fn open_meteo(p: &Place) -> Option<(Now, Vec<Hour>, Option<Sun>)> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,precipitation_probability,wind_speed_10m,weather_code,is_day&daily=sunrise,sunset&forecast_hours=24&timezone=auto",
        p.lat, p.lon
    );
    let body = JsonObject::Parse(&HSTRING::from(fetch(&url)?)).ok()?;
    let c = body.GetNamedObject(&HSTRING::from("current")).ok()?;
    let num = |k: &str| c.GetNamedNumber(&HSTRING::from(k)).ok();
    let now = Now {
        temp: num("temperature_2m")? as f32,
        feels: num("apparent_temperature")? as f32,
        humidity: num("relative_humidity_2m")? as f32,
        wind: num("wind_speed_10m")? as f32,
        sky: sky(num("weather_code")? as u32),
        day: num("is_day")? != 0.0,
    };
    Some((now, hourly(&body).unwrap_or_default(), daily_sun(&body)))
}

fn daily_sun(body: &JsonObject) -> Option<Sun> {
    let d = body.GetNamedObject(&HSTRING::from("daily")).ok()?;
    let first = |k: &str| d.GetNamedArray(&HSTRING::from(k)).ok()?.GetStringAt(0).ok().map(|s| s.to_string());
    let (rise, set) = (parse_clock(&first("sunrise")?)?, parse_clock(&first("sunset")?)?);
    (rise < set).then_some(Sun { rise, set })
}

fn hourly(body: &JsonObject) -> Option<Vec<Hour>> {
    let h = body.GetNamedObject(&HSTRING::from("hourly")).ok()?;
    let col = |k: &str| h.GetNamedArray(&HSTRING::from(k)).ok();
    let (time, temp, rain, wind, code, day) = (col("time")?, col("temperature_2m")?, col("precipitation_probability")?, col("wind_speed_10m")?, col("weather_code")?, col("is_day")?);
    let n = |a: &windows::Data::Json::JsonArray, i: u32| a.GetNumberAt(i).ok();
    (0..time.Size().ok()?).map(|i| {
        let stamp = time.GetStringAt(i).ok()?.to_string();
        Some(Hour {
            hour: stamp.get(11..13)?.parse().ok()?,
            temp: n(&temp, i)? as f32,
            rain: n(&rain, i).unwrap_or(0.0) as u8,
            wind: n(&wind, i)? as f32,
            sky: sky(n(&code, i)? as u32),
            day: n(&day, i)? != 0.0,
        })
    }).collect()
}

pub fn place_line(p: &Place) -> String {
    format!("{:.5},{:.5},{}", p.lat, p.lon, p.name)
}

pub fn parse_place(line: &str) -> Option<Place> {
    let (lat, rest) = line.split_once(',')?;
    let (lon, name) = rest.split_once(',')?;
    let name = name.trim();
    (!name.is_empty()).then(|| Some(Place { name: name.to_string(), lat: lat.trim().parse().ok()?, lon: lon.trim().parse().ok()? }))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_come_off() {
        assert_eq!(strip_marks("Đà Nẵng"), "Da Nang");
        assert_eq!(strip_marks("Hồ Chí Minh"), "Ho Chi Minh");
        assert_eq!(strip_marks("Cần Thơ, Huế, Vũng Tàu, Biên Hòa"), "Can Tho, Hue, Vung Tau, Bien Hoa");
        assert_eq!(strip_marks("ăâđêôơư ẮẦẼỎỰỸ Ðà Lạt"), "aadeoou AAEOUY Da Lat");
        assert_eq!(strip_marks("Paris 75"), "Paris 75", "other text stays");
    }

    #[test]
    fn typed_cities_become_what_the_geocoder_knows() {
        assert_eq!(query_name("  Hà Nội "), "Ha Noi");
        assert_eq!(query_name("TP. Hồ Chí Minh"), "Ho Chi Minh");
        assert_eq!(query_name("Thành phố Đà Nẵng"), "Da Nang");
        assert_eq!(query_name("tỉnh Lâm Đồng"), "Lam Dong");
        assert_eq!(query_name("Hà Nội, Việt Nam"), "Ha Noi");
        assert_eq!(query_name("Hue Vietnam"), "Hue");
        for short in ["HCM", "TP HCM", "TPHCM", "Sài Gòn", "Saigon"] {
            assert_eq!(query_name(short), "Ho Chi Minh", "{short}");
        }
        assert_eq!(query_name("HN"), "Ha Noi");
        assert_eq!(query_name("Tokyo"), "Tokyo");
        assert_eq!(query_name("TP"), "");
    }

    #[test]
    fn weather_codes() {
        assert_eq!(sky(0), Sky::Clear);
        assert_eq!(sky(2), Sky::PartlyCloudy);
        assert_eq!(sky(3), Sky::Cloudy);
        assert_eq!(sky(48), Sky::Fog);
        for code in [51, 55, 61, 65, 67, 80, 82] {
            assert_eq!(sky(code), Sky::Rain, "{code}");
        }
        assert_eq!(sky(73), Sky::Snow);
        assert_eq!(sky(86), Sky::Snow);
        for code in [95, 96, 99] {
            assert_eq!(sky(code), Sky::Storm, "{code}");
        }
    }

    #[test]
    fn temperatures_in_both_units() {
        assert_eq!(Unit::C.number(28.4), "28");
        assert_eq!(Unit::C.number(28.5), "29");
        assert_eq!(Unit::F.number(0.0), "32");
        assert_eq!(Unit::F.number(100.0), "212");
        assert_eq!(Unit::F.number(28.0), "82");
        assert_eq!(Unit::F.number(-40.0), "\u{2212}40", "the two scales meet at -40");
        assert_eq!(Unit::C.number(-0.4), "0", "not -0");
        assert_eq!(Unit::C.number(-0.5), "\u{2212}1", "-0.5 rounds away from zero");
        assert_eq!(Unit::F.number(-17.8), "0", "-17.8 C is 0.04 F: not -0 either");
        assert_eq!(Unit::C.number(-3.2), "\u{2212}3");
        assert_eq!(Unit::C.number(-12.6), "\u{2212}13");
        assert_eq!(Unit::F.number(-89.0), "\u{2212}128", "the coldest places on Earth: three digits");
        assert_eq!(Unit::F.number(-89.2), "\u{2212}129", "-128.56 F rounds to -129");
        assert_eq!(Unit::F.number(54.0), "129", "and the hottest");
        assert!(!Unit::C.number(-3.2).contains('-'), "no hyphen-minus");
        assert_eq!((Unit::C.symbol(), Unit::F.symbol()), ("°C", "°F"));
        for u in [Unit::C, Unit::F] {
            assert_eq!(Unit::from_tag(u.tag()), Some(u));
        }
        assert_eq!(Unit::from_tag("k"), None);
    }

    #[test]
    fn old_conditions_are_stale_after_ninety_minutes() {
        let at = |h: u32, m: u32| crate::todo::stamp(20261029, h, m);
        let st = |updated| State { updated, ..State::default() };
        assert!(!st(Some(at(1, 0))).is_stale(at(2, 30)), "exactly 90 minutes is still fresh");
        assert!(st(Some(at(1, 0))).is_stale(at(2, 31)));
        assert!(!st(None).is_stale(at(23, 0)), "never fetched: not 'old', just absent");
        assert!(st(Some(crate::todo::stamp(20261028, 23, 0))).is_stale(at(1, 0)));
        assert!(!st(Some(crate::todo::stamp(20261028, 23, 30))).is_stale(at(0, 40)));
    }

    #[test]
    fn outlook_tells_rain_heat_and_wind() {
        let h = |hour: u8, temp: f32, rain: u8, wind: f32, day: bool| Hour { hour, temp, rain, wind, sky: Sky::Clear, day };
        let dry = outlook(&[h(9, 28.0, 10, 8.0, true), h(13, 33.0, 20, 12.0, true), h(21, 34.0, 0, 5.0, false)]);
        assert_eq!((dry.rain, dry.wind), (None, None), "no rain, light wind");
        assert_eq!(dry.high.map(|h| h.hour), Some(13), "the hottest by day, not the warm night");
        let wet = outlook(&[h(9, 28.0, 30, 8.0, true), h(15, 30.0, 70, 35.0, true), h(16, 29.0, 90, 40.0, true)]);
        assert_eq!(wet.rain.map(|h| h.hour), Some(15), "first likely hour, not the wettest");
        assert_eq!(wet.wind.map(|h| h.hour), Some(16), "strongest wind");
        assert_eq!(outlook(&[h(2, 20.0, 0, 5.0, false)]).high, None, "no daytime: no high");
    }

    #[test]
    fn every_sky_has_words_and_colours() {
        for sky in [Sky::Clear, Sky::PartlyCloudy, Sky::Cloudy, Sky::Fog, Sky::Rain, Sky::Snow, Sky::Storm] {
            assert!(!describe(sky).is_empty());
            for day in [true, false] {
                let (a, b) = tints(sky, day);
                assert!([a.0, a.1, a.2, b.0, b.1, b.2].iter().all(|c| (0.0..=1.0).contains(c)), "{sky:?}");
            }
        }
        assert_ne!(tints(Sky::Clear, true), tints(Sky::Clear, false), "sun by day, moon by night");
    }

    #[test]
    #[ignore = "uses the network: Open-Meteo's geocoder and forecast"]
    fn live_lookup_and_conditions() {
        unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
        for (typed, expect) in [("Đà Nẵng", "Đà Nẵng"), ("ha noi", "Hà Nội"), ("TP. Hồ Chí Minh", "Hồ Chí Minh"), ("HCM", "Hồ Chí Minh"), ("Huế", "Huế")] {
            let p = find_place(typed).unwrap_or_else(|| panic!("{typed} not found"));
            assert!(p.name.contains(expect), "{typed} -> {}", p.name);
            assert!((8.0..24.0).contains(&p.lat) && (102.0..110.0).contains(&p.lon), "{typed} is in Vietnam: {p:?}");
        }
        assert!(find_place("zzzxqwv").is_none(), "nonsense is not found");
        let (now, hours, sun) = current(&find_place("Đà Nẵng").unwrap()).expect("conditions");
        let sun = sun.expect("sunrise and sunset");
        assert!((4 * 60..8 * 60).contains(&sun.rise) && (16 * 60..20 * 60).contains(&sun.set), "{sun:?}");
        assert!((-5.0..50.0).contains(&now.temp) && (0.0..=100.0).contains(&now.humidity), "{now:?}");
        assert_eq!(hours.len(), 24, "{hours:?}");
        println!("Da Nang now: {now:?}
{:?}", outlook(&hours));
    }


    #[test]
    fn the_sun_clock_reads_open_meteo_stamps_and_places_the_sun() {
        assert_eq!(parse_clock("2026-11-05T05:42"), Some(342));
        assert_eq!(parse_clock("2026-11-05T17:48"), Some(1068));
        assert_eq!((parse_clock("2026-11-05T24:00"), parse_clock("2026-11-05"), parse_clock("")), (None, None, None));
        let sun = Sun { rise: 342, set: 1068 };
        assert_eq!(sun.pos(100), SunPos::Dawn);
        assert_eq!(sun.pos(342), SunPos::Day(0.0));
        assert_eq!(sun.pos(705), SunPos::Day(0.5));
        assert_eq!(sun.pos(1068), SunPos::Dusk);
        assert_eq!((sun.daylight_left(1000), sun.daylight_left(1068), sun.daylight_left(1300)), (68, 0, 0));
        assert_eq!((sun.dark_left(0), sun.dark_left(100), sun.dark_left(1068), sun.dark_left(1300)), (342, 242, 714, 482), "minutes to the next sunrise, across midnight");
        assert_eq!(sun.night_progress(1068), 0.0);
        assert!((sun.night_progress(1068 + 357) - 0.5).abs() < 1e-6, "half way at the middle of the night (midnight is 372 min in)");
        assert!((sun.night_progress(341) - (1.0 - 1.0 / 714.0)).abs() < 1e-4, "a minute before sunrise it is nearly at the end");
        assert!((0..1440).all(|m| (0.0..=1.0).contains(&sun.night_progress(m))));
    }

    #[test]
    fn place_round_trips_through_settings() {
        let p = Place { name: "Đà Nẵng".into(), lat: 16.06778, lon: 108.22083 };
        assert_eq!(parse_place(&place_line(&p)), Some(p));
        assert_eq!(parse_place("1.5,2.5,Tên, có phẩy"), Some(Place { name: "Tên, có phẩy".into(), lat: 1.5, lon: 2.5 }));
        assert_eq!(parse_place("x,2,Hue"), None);
        assert_eq!(parse_place("1,2,"), None);
    }

    fn wttr_day(date: &str, temps: [u8; 8], code: u16) -> String {
        let hours: Vec<String> = temps.iter().enumerate().map(|(i, t)| {
            format!(r#"{{"time":"{}","tempC":"{t}","chanceofrain":"{}","windspeedKmph":"{}","weatherCode":"{code}"}}"#, i * 300, 10 * i, 5 + i)
        }).collect();
        format!(r#"{{"date":"{date}","astronomy":[{{"sunrise":"06:00 AM","sunset":"05:31 PM"}}],"hourly":[{}]}}"#, hours.join(","))
    }

    fn wttr_sample() -> JsonObject {
        let body = format!(
            r#"{{"current_condition":[{{"temp_C":"26","FeelsLikeC":"30","humidity":"92","windspeedKmph":"4","weatherCode":"113"}}],"weather":[{},{}]}}"#,
            wttr_day("2026-12-08", [20, 23, 26, 29, 32, 29, 26, 23], 176),
            wttr_day("2026-12-09", [21, 22, 23, 24, 25, 26, 27, 28], 116),
        );
        JsonObject::Parse(&HSTRING::from(body)).unwrap()
    }

    #[test]
    fn wttr_reads_twelve_hour_clocks() {
        assert_eq!(parse_ampm("06:00 AM"), Some(360));
        assert_eq!(parse_ampm("05:31 PM"), Some(17 * 60 + 31));
        assert_eq!(parse_ampm("12:05 AM"), Some(5));
        assert_eq!(parse_ampm("12:30 PM"), Some(12 * 60 + 30));
        assert_eq!(parse_ampm("13:00 PM"), None);
        assert_eq!(parse_ampm("noon"), None);
    }

    #[test]
    fn wttr_codes_map_to_the_same_skies() {
        assert_eq!(wttr_sky(113), Sky::Clear);
        assert_eq!(wttr_sky(116), Sky::PartlyCloudy);
        assert_eq!(wttr_sky(122), Sky::Cloudy);
        assert_eq!(wttr_sky(248), Sky::Fog);
        assert_eq!(wttr_sky(176), Sky::Rain);
        assert_eq!(wttr_sky(308), Sky::Rain);
        assert_eq!(wttr_sky(338), Sky::Snow);
        assert_eq!(wttr_sky(389), Sky::Storm);
        assert_eq!(wttr_sky(1), Sky::Cloudy);
    }

    #[test]
    fn wttr_fills_now_sun_and_twenty_four_hours_from_the_current_hour() {
        let (now, hours, sun) = from_wttr(&wttr_sample(), 22).unwrap();
        assert_eq!(now, Now { temp: 26.0, feels: 30.0, humidity: 92.0, wind: 4.0, sky: Sky::Clear, day: false });
        assert_eq!(sun, Some(Sun { rise: 360, set: 17 * 60 + 31 }));
        assert_eq!(hours.len(), 24);
        assert_eq!(hours.iter().map(|h| h.hour).take(4).collect::<Vec<_>>(), vec![22, 23, 0, 1]);
        assert!((hours[0].temp - (23.0 - 2.0 / 3.0)).abs() < 0.001, "22:00 sits a third of the way from 21:00 to the next day's 00:00, got {}", hours[0].temp);
        assert_eq!((hours[0].rain, hours[0].wind, hours[0].sky, hours[0].day), (70, 12.0, Sky::Rain, false));
        assert_eq!((hours[2].temp, hours[2].sky), (21.0, Sky::PartlyCloudy), "midnight is the next day's first slot");
        assert!(hours[10].day, "08:00 is after sunrise");
    }

    #[test]
    fn wttr_without_numbers_gives_nothing() {
        let body = JsonObject::Parse(&HSTRING::from(r#"{"current_condition":[{"temp_C":"x"}],"weather":[]}"#)).unwrap();
        assert!(from_wttr(&body, 10).is_none());
    }
}
