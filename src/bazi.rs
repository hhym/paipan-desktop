//! 四柱排盘主流程：节气定年月、真太阳时、起运大运、十神藏干、五行统计

use crate::astro::{self, Civil};
use crate::ganzhi as gz;
use crate::lunar::{self, LunarDate};
use crate::shensha::{self, ShenSha};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CalendarKind {
    Solar,
    Lunar,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BirthInput {
    pub calendar: CalendarKind,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub lunar_leap: bool,
    pub hour: u32,
    pub minute: u32,
    pub male: bool,
    pub longitude: f64,
    pub latitude: f64,
    pub true_solar: bool,
    pub late_zi_next_day: bool,
    pub tz: f64,
}

impl Default for BirthInput {
    fn default() -> Self {
        Self {
            calendar: CalendarKind::Solar,
            year: 1990,
            month: 5,
            day: 20,
            lunar_leap: false,
            hour: 12,
            minute: 0,
            male: true,
            longitude: 116.4074,
            latitude: 39.9042,
            true_solar: true,
            late_zi_next_day: false,
            tz: 8.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HiddenStem {
    pub stem: usize,
    pub ten_god: String,
    pub siling: bool,
}

#[derive(Clone, Debug)]
pub struct Pillar {
    pub stem: usize,
    pub branch: usize,
    pub gz: String,
    pub ten_god: String,
    pub hidden: Vec<HiddenStem>,
    pub nayin: String,
    pub xingyun: String,
    pub zizuo: String,
    pub kongwang: String,
    pub shensha: Vec<ShenSha>,
}

#[derive(Clone, Debug)]
pub struct DaYun {
    pub stem: usize,
    pub branch: usize,
    pub gz: String,
    pub start_age: u32,
    pub start_year: i32,
    pub ten_god: String,
    pub liunian: Vec<(i32, String)>,
}

#[derive(Clone, Debug)]
pub struct Chart {
    pub input: BirthInput,
    pub solar: Civil,
    pub lunar: LunarDate,
    pub solar_true: Option<Civil>,
    pub lon_offset_min: f64,
    pub eot_min: f64,
    pub pillars: [Pillar; 4],
    pub day_master: usize,
    pub prev_jie: (String, Civil),
    pub next_jie: (String, Civil),
    pub days_to_jie: f64,
    pub days_prev_jie: f64,
    pub days_next_jie: f64,
    pub terms: Vec<(String, Civil)>,
    pub start_age_text: String,
    pub start_date_text: String,
    pub dayun: Vec<DaYun>,
    pub wuxing: [f64; 5],
    pub wuxing_hidden: [f64; 5],
    pub taiyuan: String,
    pub kongwang_year: String,
    pub kongwang_day: String,
    pub shengxiao: String,
    pub lunar_text: String,
    pub jieqi_month: String,
    pub shun: bool,
}

fn pillar_of(
    stem: usize,
    branch: usize,
    day_master: usize,
    is_day: bool,
    kong: &str,
    si_stem: usize,
    shens: &[ShenSha],
    idx: usize,
) -> Pillar {
    let gzi = gz::gz_index(stem, branch);
    let hidden = gz::HIDDEN[branch % 12]
        .iter()
        .map(|&s| HiddenStem {
            stem: s,
            ten_god: gz::shishen(day_master, s).to_string(),
            siling: idx == 1 && s == si_stem,
        })
        .collect();
    Pillar {
        stem,
        branch,
        gz: gz::gz_text(stem, branch),
        ten_god: if is_day {
            "日主".to_string()
        } else {
            gz::shishen(day_master, stem).to_string()
        },
        hidden,
        nayin: gz::nayin(gzi).to_string(),
        xingyun: gz::changsheng(day_master, branch).to_string(),
        zizuo: gz::changsheng(stem, branch).to_string(),
        kongwang: kong.to_string(),
        shensha: shens
            .iter()
            .filter(|s| s.pillar == idx)
            .cloned()
            .collect(),
    }
}

pub fn compute(input: &BirthInput) -> Chart {
    // 1. 标准时间（出生地所在时区的地方时）
    let (sy, sm, sd) = if input.calendar == CalendarKind::Solar {
        (input.year, input.month, input.day)
    } else {
        let jd = lunar::lunar_to_solar(input.year, input.month, input.lunar_leap, input.day)
            .unwrap_or_else(|| {
                astro::jd_from_civil(&Civil::new(input.year, input.month, input.day, 0, 0, 0.0))
            });
        let c = astro::civil_from_jd(jd);
        (c.year, c.month, c.day)
    };

    let standard = Civil::new(sy, sm, sd, input.hour, input.minute, 0.0);
    let jd_std_local = astro::jd_from_civil(&standard);
    let jd_std_ut = jd_std_local - input.tz / 24.0;

    // 2. 真太阳时修正
    let lon_offset_min = (input.longitude - input.tz * 15.0) * 4.0;
    let eot_min = astro::equation_of_time(jd_std_ut + astro::delta_t_for_jd(jd_std_ut) / 86400.0);
    let total_offset_min = lon_offset_min + eot_min;

    let jd_work = if input.true_solar {
        jd_std_local + total_offset_min / 1440.0
    } else {
        jd_std_local
    };

    let work_civil = astro::civil_from_jd(jd_work);
    let solar_true = if input.true_solar {
        Some(work_civil)
    } else {
        None
    };

    // 3. 农历信息按标准时（北京时间）判定
    let lunar = lunar::solar_to_lunar(jd_std_local);

    // 4. 日柱
    let mut day_jdn = astro::jdn_from_ymd(work_civil.year, work_civil.month, work_civil.day);
    let hour_branch = {
        let h = work_civil.hour as f64 + work_civil.minute as f64 / 60.0;
        (((h + 1.0) / 2.0).floor() as i64 % 12) as usize
    };
    if input.late_zi_next_day && work_civil.hour >= 23 {
        day_jdn += 1;
    }
    let day_index = (((day_jdn + 49) % 60 + 60) % 60) as usize;
    let (day_stem, day_branch) = gz::index_to_gz(day_index);

    // 5. 年柱（立春为界）
    // 节气时刻是天文瞬刻，必须与同一时间基准比较：用标准时（北京时）jd_std_local。
    // 若拿真太阳时去比，经度差最大可偏 1~2 小时，立春/交节当日会排错年月柱。
    let lichun_this = astro::term_jd_ut(standard.year, 2) + 8.0 / 24.0;
    let year_for_pillar = if jd_std_local >= lichun_this {
        standard.year
    } else {
        standard.year - 1
    };
    let year_index = (((year_for_pillar - 4) % 60 + 60) % 60) as usize;
    let (year_stem, year_branch) = gz::index_to_gz(year_index);

    // 6. 月柱（以十二节为界）
    let mut jie_list: Vec<(usize, f64)> = Vec::new();
    for y in (standard.year - 1)..=(standard.year + 1) {
        for (k, &ti) in astro::JIE_INDEX.iter().enumerate() {
            jie_list.push((k, astro::term_jd_ut(y, ti) + 8.0 / 24.0));
        }
    }
    jie_list.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    let mut cur = (0usize, 0.0f64);
    let mut next = (0usize, 0.0f64);
    for i in 0..jie_list.len() {
        if jie_list[i].1 <= jd_std_local {
            cur = jie_list[i];
            if i + 1 < jie_list.len() {
                next = jie_list[i + 1];
            }
        }
    }
    let month_branch = astro::JIE_BRANCH[cur.0];
    let offset = (month_branch + 12 - 2) % 12;
    let yin_stem = (year_stem % 5) * 2 + 2;
    let month_stem = (yin_stem + offset) % 10;

    // 7. 时柱（五鼠遁）
    let zi_stem = (day_stem % 5) * 2;
    let hour_stem = (zi_stem + hour_branch) % 10;

    // 8. 人元司令
    let days_after_jie = jd_std_local - cur.1;
    let si_stem = gz::siling_stem(month_branch, days_after_jie);

    // 9. 神煞
    let stems = [year_stem, month_stem, day_stem, hour_stem];
    let branches = [year_branch, month_branch, day_branch, hour_branch];
    let shens = shensha::compute(&stems, &branches);

    let kong_year = gz::kongwang(gz::gz_index(year_stem, year_branch));
    let kong_day = gz::kongwang(day_index);

    let pillars = [
        pillar_of(
            year_stem, year_branch, day_stem, false, &kong_year, si_stem, &shens, 0,
        ),
        pillar_of(
            month_stem, month_branch, day_stem, false, &kong_year, si_stem, &shens, 1,
        ),
        pillar_of(
            day_stem, day_branch, day_stem, true, &kong_day, si_stem, &shens, 2,
        ),
        pillar_of(
            hour_stem, hour_branch, day_stem, false, &kong_day, si_stem, &shens, 3,
        ),
    ];

    // 10. 节气表（出生年）
    let mut terms: Vec<(String, Civil)> = Vec::new();
    for i in 0..24 {
        let jd = astro::term_jd_ut(standard.year, i) + 8.0 / 24.0;
        terms.push((astro::TERM_NAMES[i].to_string(), astro::civil_from_jd(jd)));
    }

    // 11. 起运
    let shun = (gz::STEM_YANG[year_stem] && input.male)
        || (!gz::STEM_YANG[year_stem] && !input.male);
    let days = if shun {
        next.1 - jd_std_local
    } else {
        jd_std_local - cur.1
    };
    let years_f = days / 3.0;
    let years = years_f.floor() as u32;
    let rem = years_f - years as f64;
    let months = (rem * 12.0).floor() as u32;
    let rem2 = rem * 12.0 - months as f64;
    let days_extra = (rem2 * 30.0).round() as u32;

    let start_age_text = format!("{}岁{}个月{}天起运", years, months, days_extra);
    let start_jd = jd_std_local
        + years as f64 * 365.2422
        + months as f64 * 30.4368
        + days_extra as f64;
    let start_civil = astro::civil_from_jd(start_jd);
    let start_date_text = format!(
        "{:04}年{:02}月{:02}日交运",
        start_civil.year, start_civil.month, start_civil.day
    );

    // 12. 大运、流年
    let mut dayun = Vec::new();
    let dir: i32 = if shun { 1 } else { -1 };
    let month_gz = gz::gz_index(month_stem, month_branch) as i32;
    for i in 0..10 {
        let idx = ((month_gz + dir * (i + 1)) % 60 + 60) % 60;
        let (s, b) = gz::index_to_gz(idx as usize);
        let start_age = years + i as u32 * 10;
        let start_year = start_civil.year + i as i32 * 10;
        let mut liunian = Vec::new();
        for k in 0..10 {
            let y = start_year + k;
            let yi = (((y - 4) % 60 + 60) % 60) as usize;
            let (ls, lb) = gz::index_to_gz(yi);
            liunian.push((y, gz::gz_text(ls, lb)));
        }
        dayun.push(DaYun {
            stem: s,
            branch: b,
            gz: gz::gz_text(s, b),
            start_age,
            start_year,
            ten_god: gz::shishen(day_stem, s).to_string(),
            liunian,
        });
    }

    // 13. 五行统计
    let mut wuxing = [0.0f64; 5];
    let mut wuxing_hidden = [0.0f64; 5];
    for i in 0..4 {
        wuxing[gz::STEM_WX[stems[i]]] += 1.0;
        wuxing[gz::BRANCH_WX[branches[i]]] += 1.0;
        for &h in gz::HIDDEN[branches[i] % 12].iter() {
            wuxing_hidden[gz::STEM_WX[h]] += 1.0;
        }
    }

    let taiyuan = gz::gz_text((month_stem + 1) % 10, (month_branch + 3) % 12);

    Chart {
        input: input.clone(),
        solar: standard,
        lunar,
        solar_true,
        lon_offset_min,
        eot_min,
        pillars,
        day_master: day_stem,
        prev_jie: (
            astro::TERM_NAMES[astro::JIE_INDEX[cur.0]].to_string(),
            astro::civil_from_jd(cur.1),
        ),
        next_jie: (
            astro::TERM_NAMES[astro::JIE_INDEX[next.0]].to_string(),
            astro::civil_from_jd(next.1),
        ),
        days_to_jie: days,
        days_prev_jie: jd_std_local - cur.1,
        days_next_jie: next.1 - jd_std_local,
        terms,
        start_age_text,
        start_date_text,
        dayun,
        wuxing,
        wuxing_hidden,
        taiyuan,
        kongwang_year: kong_year,
        kongwang_day: kong_day,
        shengxiao: gz::ZODIAC[year_branch].to_string(),
        lunar_text: lunar.text(),
        jieqi_month: format!(
            "{}月（{} 起）",
            gz::BRANCHES[month_branch],
            astro::TERM_NAMES[astro::JIE_INDEX[cur.0]]
        ),
        shun,
    }
}

impl Chart {
    /// 便于复制/存档的纯文本盘面
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str("四柱排盘 · 桌面版\n");
        s.push_str("────────────────────────\n");
        s.push_str(&format!(
            "公历：{}  星期{}\n",
            self.solar.stamp(),
            "日一二三四五六"
                .chars()
                .nth(self.solar.weekday() as usize)
                .unwrap_or('日')
        ));
        s.push_str(&format!("农历：{}\n", self.lunar_text));
        s.push_str(&format!(
            "性别：{}\n",
            if self.input.male { "男" } else { "女" }
        ));
        if let Some(t) = self.solar_true {
            s.push_str(&format!(
                "真太阳时：{:02}:{:02}:{:02}（经度差 {:+.1} 分，均时差 {:+.1} 分）\n",
                t.hour,
                t.minute,
                t.second.floor() as i32,
                self.lon_offset_min,
                self.eot_min
            ));
        }
        s.push_str(&format!(
            "节气：{} 后 {:.1} 天 / 距 {} 尚有 {:.1} 天\n",
            self.prev_jie.0, self.days_prev_jie, self.next_jie.0, self.days_next_jie
        ));
        s.push_str("────────────────────────\n");
        let labels = ["年柱", "月柱", "日柱", "时柱"];
        for (i, p) in self.pillars.iter().enumerate() {
            let hidden: Vec<String> = p
                .hidden
                .iter()
                .map(|h| {
                    format!(
                        "{}{}{}",
                        gz::STEMS[h.stem],
                        h.ten_god,
                        if h.siling { "*" } else { "" }
                    )
                })
                .collect();
            let ss: Vec<String> = p.shensha.iter().map(|x| x.name.to_string()).collect();
            s.push_str(&format!(
                "{} {}  {}  藏干[{}]  纳音{}  星运{}  空亡{}\n",
                labels[i],
                p.gz,
                p.ten_god,
                hidden.join(" "),
                p.nayin,
                p.xingyun,
                if i < 2 { &self.kongwang_year } else { &self.kongwang_day }
            ));
            if !ss.is_empty() {
                s.push_str(&format!("    神煞：{}\n", ss.join("、")));
            }
        }
        s.push_str("────────────────────────\n");
        let names = ["木", "火", "土", "金", "水"];
        let total: f64 = self.wuxing.iter().sum();
        let mut wxs = Vec::new();
        for i in 0..5 {
            if self.wuxing[i] > 0.0 {
                wxs.push(format!(
                    "{}{:.0}({:.0}%)",
                    names[i],
                    self.wuxing[i],
                    self.wuxing[i] / total * 100.0
                ));
            }
        }
        s.push_str(&format!("五行：{}\n", wxs.join("  ")));
        s.push_str(&format!("胎元：{}\n", self.taiyuan));
        s.push_str(&format!(
            "{}，{}{}\n",
            self.start_age_text,
            self.start_date_text,
            if self.shun { "（顺排）" } else { "（逆排）" }
        ));
        s.push_str("────────────────────────\n大运：\n");
        for d in &self.dayun {
            let ln: Vec<String> = d
                .liunian
                .iter()
                .map(|(y, g)| format!("{}{}", g, y))
                .collect();
            s.push_str(&format!(
                "{} 起 {:>2}岁 {:>4}年起  {}\n",
                d.gz,
                d.start_age,
                d.start_year,
                ln.join(" ")
            ));
        }
        s
    }
}
