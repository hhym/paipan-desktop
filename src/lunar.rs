//! 农历（夏历）换算
//! 朔望月时刻依据 Meeus《Astronomical Algorithms》第 49 章，含行星摄动项；
//! 月序以冬至所在月为十一月，无中气之月置闰。全部时刻按北京时间（UTC+8）判定。

use crate::astro;

const SYNODIC: f64 = 29.530588861;

#[derive(Clone, Copy, Debug, Default)]
pub struct LunarDate {
    pub year: i32,
    pub month: u32,
    pub is_leap: bool,
    pub day: u32,
    pub month_days: u32,
}

impl LunarDate {
    pub fn month_name(&self) -> String {
        let n = match self.month {
            1 => "正",
            11 => "十一",
            12 => "十二",
            m => NUM[m as usize],
        };
        if self.is_leap {
            format!("闰{}月", n)
        } else {
            format!("{}月", n)
        }
    }

    pub fn day_name(&self) -> String {
        day_name(self.day)
    }

    pub fn text(&self) -> String {
        format!("{}年{} {}", self.year, self.month_name(), self.day_name())
    }
}

const NUM: [&str; 13] = [
    "", "一", "二", "三", "四", "五", "六", "七", "八", "九", "十", "十一", "十二",
];

pub fn day_name(d: u32) -> String {
    const DIGIT: [&str; 11] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九", "十"];
    match d {
        1..=10 => format!("初{}", DIGIT[d as usize]),
        11..=19 => format!("十{}", DIGIT[(d - 10) as usize]),
        20 => "二十".into(),
        21..=29 => format!("廿{}", DIGIT[(d - 20) as usize]),
        30 => "三十".into(),
        _ => format!("{}", d),
    }
}

/// 第 k 个朔的 TT 儒略日（k=0 对应 2000-01-06 附近）
pub fn new_moon_jde(k: i32) -> f64 {
    let kf = k as f64;
    let t = kf / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t3 * t;
    let mut jde = 2451550.09766 + SYNODIC * kf + 0.00015437 * t2 - 0.000000150 * t3
        + 0.00000000073 * t4;
    let e = 1.0 - 0.002516 * t - 0.0000074 * t2;
    let m = (2.5534 + 29.10535670 * kf - 0.0000014 * t2 - 0.00000011 * t3).to_radians();
    let mp = (201.5643 + 385.81693528 * kf + 0.0107582 * t2 + 0.00001238 * t3
        - 0.000000058 * t4)
        .to_radians();
    let f = (160.7108 + 390.67050284 * kf - 0.0016118 * t2 - 0.00000227 * t3
        + 0.000000011 * t4)
        .to_radians();
    let om = (124.7746 - 1.56375588 * kf + 0.0020672 * t2 + 0.00000215 * t3).to_radians();

    jde += -0.40720 * mp.sin()
        + 0.17241 * e * m.sin()
        + 0.01608 * (2.0 * mp).sin()
        + 0.01039 * (2.0 * f).sin()
        + 0.00739 * e * (mp - m).sin()
        - 0.00514 * e * (mp + m).sin()
        + 0.00208 * e * e * (2.0 * m).sin()
        - 0.00111 * (mp - 2.0 * f).sin()
        - 0.00057 * (mp + 2.0 * f).sin()
        + 0.00056 * e * (2.0 * mp + m).sin()
        - 0.00042 * (3.0 * mp).sin()
        + 0.00042 * e * (m + 2.0 * f).sin()
        + 0.00038 * e * (m - 2.0 * f).sin()
        - 0.00024 * e * (2.0 * mp - m).sin()
        - 0.00017 * om.sin()
        - 0.00007 * (mp + 2.0 * m).sin()
        + 0.00004 * (2.0 * mp - 2.0 * f).sin()
        + 0.00004 * (3.0 * m).sin()
        + 0.00003 * (mp + m - 2.0 * f).sin()
        + 0.00003 * (2.0 * mp + 2.0 * f).sin()
        - 0.00003 * (mp + m + 2.0 * f).sin()
        + 0.00003 * (mp - m + 2.0 * f).sin()
        - 0.00002 * (mp - m - 2.0 * f).sin()
        - 0.00002 * (3.0 * mp + m).sin()
        + 0.00002 * (4.0 * mp).sin();

    // 行星摄动修正
    let a = |base: f64, coef: f64| (base + coef * kf).to_radians();
    jde += 0.000325 * a(299.77, 0.107408).sin()
        + 0.000165 * a(251.88, 0.016321).sin()
        + 0.000164 * a(251.83, 26.651886).sin()
        + 0.000126 * a(349.42, 36.412478).sin()
        + 0.000110 * a(84.66, 18.206239).sin()
        + 0.000062 * a(141.74, 53.303771).sin()
        + 0.000060 * a(207.14, 2.453732).sin()
        + 0.000056 * a(154.84, 7.306860).sin()
        + 0.000047 * a(34.52, 27.261239).sin()
        + 0.000042 * a(207.19, 0.121824).sin()
        + 0.000040 * a(291.34, 1.844379).sin()
        + 0.000037 * a(161.72, 24.198154).sin()
        + 0.000035 * a(239.56, 25.513099).sin()
        + 0.000023 * a(331.55, 3.592518).sin();
    jde
}

/// 第 k 个朔的北京时间儒略日
fn new_moon_bj(k: i32) -> f64 {
    let jde = new_moon_jde(k);
    jde - astro::delta_t_for_jd(jde) / 86400.0 + 8.0 / 24.0
}

fn term_bj(year: i32, idx: usize) -> f64 {
    astro::term_jd_ut(year, idx) + 8.0 / 24.0
}

fn winter_solstice_bj(year: i32) -> f64 {
    term_bj(year, 23)
}

/// 找到满足 nm(k) <= jd < nm(k+1) 的 k
fn k_before(jd: f64) -> i32 {
    let k0 = ((jd - 2451550.09766) / SYNODIC).floor() as i32;
    let mut k = k0;
    while new_moon_bj(k) > jd {
        k -= 1;
    }
    while new_moon_bj(k + 1) <= jd {
        k += 1;
    }
    k
}

#[derive(Clone, Copy, Debug)]
pub struct MonthSeg {
    pub start: f64,
    pub month: u32,
    pub leap: bool,
    pub lunar_year: i32,
}

/// 生成覆盖某公历年的连续月段（自上年十一月起）
pub fn segments_for_year(year: i32) -> Vec<MonthSeg> {
    let ws_prev = winter_solstice_bj(year - 1);
    let ws_next = winter_solstice_bj(year);
    let k0 = k_before(ws_prev);
    let k1 = k_before(ws_next);
    let n = (k1 - k0) as usize;

    let starts: Vec<f64> = (0..=n).map(|i| new_moon_bj(k0 + i as i32)).collect();

    // 中气时刻
    let mut zhongqi: Vec<f64> = Vec::new();
    for y in (year - 1)..=(year + 1) {
        for &zi in astro::ZHONGQI_INDEX.iter() {
            zhongqi.push(term_bj(y, zi));
        }
    }
    zhongqi.sort_by(|a, b| a.partial_cmp(b).unwrap());

    // 中气按「日」归属：月段起点所在日 0 时起，至下一月段起点所在日 0 时止。
    // 若按瞬时判定，中气落在朔之后几个小时就会把该月误算成无中气月（如 2025 年闰六月）。
    let has_zhongqi = |a: f64, b: f64| {
        let (da, db) = (day_start(a), day_start(b));
        zhongqi.iter().any(|&z| {
            let dz = day_start(z);
            dz >= da && dz < db
        })
    };

    let mut leap_idx: Option<usize> = None;
    if n == 13 {
        for i in 1..n {
            if !has_zhongqi(starts[i], starts[i + 1]) {
                leap_idx = Some(i);
                break;
            }
        }
        if leap_idx.is_none() && !has_zhongqi(starts[0], starts[1]) {
            leap_idx = Some(0);
        }
    }

    let mut out = Vec::new();
    let mut month: u32 = 11;
    let mut lyear = astro::civil_from_jd(ws_prev).year;
    for i in 0..n {
        if Some(i) == leap_idx {
            out.push(MonthSeg {
                start: starts[i],
                month,
                leap: true,
                lunar_year: lyear,
            });
        } else {
            if i > 0 {
                month += 1;
                if month > 12 {
                    month = 1;
                    lyear += 1;
                }
            }
            out.push(MonthSeg {
                start: starts[i],
                month,
                leap: false,
                lunar_year: lyear,
            });
        }
    }
    out
}

/// 取某时刻所在公历日的 0 时（儒略日）
fn day_start(jd: f64) -> f64 {
    (jd + 0.5).floor() - 0.5
}

fn locate(bj_jd: f64) -> LunarDate {
    let year = astro::civil_from_jd(bj_jd).year;
    for y in [year, year + 1, year - 1] {
        let segs = segments_for_year(y);
        for (i, seg) in segs.iter().enumerate() {
            let next = if i + 1 < segs.len() {
                segs[i + 1].start
            } else {
                seg.start + 30.0
            };
            let start0 = day_start(seg.start);
            let next0 = day_start(next);
            if bj_jd >= start0 && bj_jd < next0 {
                let day = (bj_jd - start0).floor() as u32 + 1;
                let days = (next0 - start0).round() as u32;
                return LunarDate {
                    year: seg.lunar_year,
                    month: seg.month,
                    is_leap: seg.leap,
                    day,
                    month_days: days,
                };
            }
        }
    }
    LunarDate::default()
}

/// 北京时间儒略日 -> 农历
pub fn solar_to_lunar(bj_jd: f64) -> LunarDate {
    locate(bj_jd)
}

/// 农历 -> 北京时间儒略日（当日 0 时）
pub fn lunar_to_solar(year: i32, month: u32, is_leap: bool, day: u32) -> Option<f64> {
    for y in [year, year + 1] {
        let segs = segments_for_year(y);
        for (i, seg) in segs.iter().enumerate() {
            if seg.lunar_year == year && seg.month == month && seg.leap == is_leap {
                let next = if i + 1 < segs.len() {
                    segs[i + 1].start
                } else {
                    seg.start + 30.0
                };
                let days = (day_start(next) - day_start(seg.start)).round() as u32;
                if day >= 1 && day <= days {
                    return Some(day_start(seg.start) + (day - 1) as f64);
                }
                return None;
            }
        }
    }
    None
}

/// 该农历年是否有闰月，返回闰几月
pub fn leap_month_of(year: i32) -> Option<u32> {
    // 年尾闰月（闰十一、闰腊月）会落在下一年的月段窗口里，两个窗口都要查
    for y in [year, year + 1] {
        if let Some(m) = segments_for_year(y)
            .iter()
            .find(|s| s.lunar_year == year && s.leap)
            .map(|s| s.month)
        {
            return Some(m);
        }
    }
    None
}

/// 农历某月天数
pub fn month_days(year: i32, month: u32, is_leap: bool) -> u32 {
    let segs = segments_for_year(year);
    for (i, seg) in segs.iter().enumerate() {
        if seg.lunar_year == year && seg.month == month && seg.leap == is_leap {
            let next = if i + 1 < segs.len() {
                segs[i + 1].start
            } else {
                seg.start + 30.0
            };
            return (day_start(next) - day_start(seg.start)).round() as u32;
        }
    }
    30
}
