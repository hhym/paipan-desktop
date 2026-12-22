//! 天文历算内核
//! 儒略日换算、太阳视黄经、二十四节气、均时差
//! 精度依据 VSOP87D 地球黄经序列，节气时刻误差在数秒内。

use std::f64::consts::PI;

pub const TERM_NAMES: [&str; 24] = [
    "小寒", "大寒", "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种",
    "夏至", "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪",
    "大雪", "冬至",
];

/// 与 TERM_NAMES 对应的太阳黄经（度）
const TERM_LON: [f64; 24] = [
    285.0, 300.0, 315.0, 330.0, 345.0, 0.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0, 105.0, 120.0,
    135.0, 150.0, 165.0, 180.0, 195.0, 210.0, 225.0, 240.0, 255.0, 270.0,
];

/// 十二「节」在 TERM_NAMES 中的下标（月令分界）
pub const JIE_INDEX: [usize; 12] = [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 0];
/// 十二「节」对应的月支（寅=2 起）
pub const JIE_BRANCH: [usize; 12] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1];
/// 十二「中气」下标
pub const ZHONGQI_INDEX: [usize; 12] = [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23];

pub fn norm360(x: f64) -> f64 {
    let r = x - 360.0 * (x / 360.0).floor();
    if r < 0.0 {
        r + 360.0
    } else {
        r
    }
}

pub fn norm180(x: f64) -> f64 {
    let mut d = norm360(x);
    if d > 180.0 {
        d -= 360.0;
    }
    d
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Civil {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: f64,
}

impl Civil {
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: f64) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        }
    }

    /// 星期：0=周日
    pub fn weekday(&self) -> u32 {
        let jdn = jdn_from_ymd(self.year, self.month, self.day);
        (((jdn + 1) % 7 + 7) % 7) as u32
    }

    pub fn hour_f64(&self) -> f64 {
        self.hour as f64 + self.minute as f64 / 60.0 + self.second / 3600.0
    }

    pub fn stamp(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            self.second.floor() as i32
        )
    }
}

pub fn jdn_from_ymd(y: i32, m: u32, d: u32) -> i64 {
    let a = (14 - m as i64) / 12;
    let y2 = y as i64 + 4800 - a;
    let m2 = m as i64 + 12 * a - 3;
    d as i64 + (153 * m2 + 2) / 5 + 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 - 32045
}

pub fn ymd_from_jdn(jdn: i64) -> (i32, u32, u32) {
    let a = jdn + 32044;
    let b = (4 * a + 3) / 146097;
    let c = a - 146097 * b / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    let year = 100 * b + d - 4800 + m / 10;
    (year as i32, month as u32, day as u32)
}

/// 地方时（含分秒）转儒略日
pub fn jd_from_civil(c: &Civil) -> f64 {
    let jdn = jdn_from_ymd(c.year, c.month, c.day);
    jdn as f64 - 0.5 + c.hour_f64() / 24.0
}

pub fn civil_from_jd(jd: f64) -> Civil {
    let mut jdn = (jd + 0.5).floor() as i64;
    let mut secs = ((jd + 0.5 - jdn as f64) * 86400.0).round() as i64;
    if secs >= 86400 {
        secs -= 86400;
        jdn += 1;
    }
    if secs < 0 {
        secs += 86400;
        jdn -= 1;
    }
    let (y, m, d) = ymd_from_jdn(jdn);
    Civil {
        year: y,
        month: m,
        day: d,
        hour: (secs / 3600) as u32,
        minute: ((secs % 3600) / 60) as u32,
        second: (secs % 60) as f64,
    }
}

/// TT - UT（秒），Espenak & Meeus 多项式
pub fn delta_t(year: f64) -> f64 {
    let y = year;
    if y < 1900.0 {
        let t = (y - 1860.0) / 100.0;
        return 7.62 + 57.36 * t + 34.45 * t * t - 5.0 * t * t * t;
    }
    if y < 1920.0 {
        let t = y - 1900.0;
        return -2.79 + 1.494119 * t - 0.0598939 * t * t + 0.0061966 * t * t * t
            - 0.000197 * t * t * t * t;
    }
    if y < 1941.0 {
        let t = y - 1920.0;
        return 21.20 + 0.84493 * t - 0.076100 * t * t + 0.0020936 * t * t * t;
    }
    if y < 1961.0 {
        let t = y - 1950.0;
        return 29.07 + 0.407 * t - t * t / 233.0 + t * t * t / 2547.0;
    }
    if y < 1986.0 {
        let t = y - 1975.0;
        return 45.45 + 1.067 * t - t * t / 260.0 - t * t * t / 718.0;
    }
    if y < 2005.0 {
        let t = y - 2000.0;
        return 63.86 + 0.3345 * t - 0.060374 * t * t + 0.0017275 * t * t * t
            + 0.000651814 * t * t * t * t
            + 0.00002373599 * t * t * t * t * t;
    }
    if y < 2050.0 {
        let t = y - 2000.0;
        return 62.92 + 0.32217 * t + 0.005589 * t * t;
    }
    if y < 2150.0 {
        let u = (y - 1820.0) / 100.0;
        return -20.0 + 32.0 * u * u - 0.5628 * (2150.0 - y);
    }
    let u = (y - 1820.0) / 100.0;
    -20.0 + 32.0 * u * u
}

pub fn delta_t_for_jd(jd: f64) -> f64 {
    let c = civil_from_jd(jd);
    delta_t(c.year as f64 + (c.month as f64 - 0.5) / 12.0)
}

/// 章动（黄经），单位角秒，取主要项
fn nutation_dpsi(t: f64) -> f64 {
    let omega = (125.04452 - 1934.136261 * t).to_radians();
    let ls = (280.4665 + 36000.7698 * t).to_radians();
    let lm = (218.3165 + 481267.8813 * t).to_radians();
    -17.20 * omega.sin() - 1.32 * (2.0 * ls).sin() - 0.23 * (2.0 * lm).sin()
        + 0.21 * (2.0 * omega).sin()
}

/// 黄赤交角（度）
fn obliquity(t: f64) -> f64 {
    let eps0 = 23.0 + 26.0 / 60.0 + 21.448 / 3600.0
        - (46.8150 * t + 0.00059 * t * t - 0.001813 * t * t * t) / 3600.0;
    let omega = (125.04452 - 1934.136261 * t).to_radians();
    eps0 + 0.00256 * omega.cos()
}

/// 太阳视黄经（度），入参为 TT 儒略日
pub fn sun_apparent_longitude(jde: f64) -> f64 {
    let earth = vsop87::vsop87d::earth(jde);
    let t = (jde - 2451545.0) / 36525.0;
    let lon = earth.longitude().to_degrees() + 180.0 + nutation_dpsi(t) / 3600.0
        - 20.4898 / earth.distance() / 3600.0;
    norm360(lon)
}

/// 某年第 idx 个节气（TERM_NAMES 下标）的 TT 儒略日
pub fn term_jde(year: i32, idx: usize) -> f64 {
    let target = TERM_LON[idx % 24];
    // 初值：1月1日起按平均节气间隔推进
    let mut jd = jdn_from_ymd(year, 1, 1) as f64 - 0.5 + 5.0 + 15.2184 * idx as f64;
    for _ in 0..24 {
        let lon = sun_apparent_longitude(jd);
        let diff = norm180(lon - target);
        if diff.abs() < 1e-8 {
            break;
        }
        jd -= diff / 0.9856473;
    }
    jd
}

/// 某年第 idx 个节气的 UT 儒略日
pub fn term_jd_ut(year: i32, idx: usize) -> f64 {
    let jde = term_jde(year, idx);
    jde - delta_t_for_jd(jde) / 86400.0
}

/// 均时差（分钟），TT 儒略日
pub fn equation_of_time(jde: f64) -> f64 {
    let t = (jde - 2451545.0) / 36525.0;
    let l0 = norm360(280.46646 + 36000.76983 * t + 0.0003032 * t * t);
    let eps = obliquity(t).to_radians();
    let lambda = sun_apparent_longitude(jde).to_radians();
    let alpha = (lambda.sin() * eps.cos()).atan2(lambda.cos()).to_degrees();
    let e = 4.0 * norm180(l0 - 0.0057183 - alpha);
    e
}

#[derive(Clone, Copy, Debug)]
pub struct TermTime {
    pub idx: usize,
    pub jd_ut: f64,
    pub is_jie: bool,
}

impl TermTime {
    pub fn name(&self) -> &'static str {
        TERM_NAMES[self.idx]
    }
}

/// 覆盖给定时刻前后的节气序列（保证有序）
pub fn terms_window(jd_ut: f64) -> Vec<TermTime> {
    let c = civil_from_jd(jd_ut + 8.0 / 24.0);
    let mut list = Vec::new();
    for y in (c.year - 1)..=(c.year + 1) {
        for i in 0..24 {
            list.push(TermTime {
                idx: i,
                jd_ut: term_jd_ut(y, i),
                is_jie: JIE_INDEX.contains(&i),
            });
        }
    }
    list.sort_by(|a, b| a.jd_ut.partial_cmp(&b.jd_ut).unwrap());
    list
}

/// 全年第 idx 个节气对应的公历显示（北京时间）
pub fn term_local_string(jd_ut: f64) -> String {
    let c = civil_from_jd(jd_ut + 8.0 / 24.0);
    format!(
        "{:02}-{:02} {:02}:{:02}",
        c.month,
        c.day,
        c.hour,
        c.minute
    )
}

pub fn deg_to_dms_text(v: f64) -> String {
    let d = v.abs();
    let deg = d.floor();
    let min_f = (d - deg) * 60.0;
    let min = min_f.floor();
    let sec = ((min_f - min) * 60.0).round();
    format!("{}{}°{:02}′{:02}″", if v < 0.0 { "-" } else { "" }, deg as i32, min as i32, sec as i32)
}

#[allow(dead_code)]
pub fn rad2deg(r: f64) -> f64 {
    r * 180.0 / PI
}
