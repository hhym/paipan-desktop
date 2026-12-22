//! 干支、五行、十神、藏干、纳音、长生、空亡等基础表与算法

pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];
pub const WUXING: [&str; 5] = ["木", "火", "土", "金", "水"];
pub const ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

/// 天干五行
pub const STEM_WX: [usize; 10] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 4];
/// 地支五行
pub const BRANCH_WX: [usize; 12] = [4, 2, 0, 0, 2, 1, 1, 2, 3, 3, 2, 4];
/// 阳干为 true
pub const STEM_YANG: [bool; 10] = [
    true, false, true, false, true, false, true, false, true, false,
];
pub const BRANCH_YANG: [bool; 12] = [
    true, false, true, false, true, false, true, false, true, false, true, false,
];

/// 地支藏干
pub const HIDDEN: [&[usize]; 12] = [
    &[9],
    &[5, 9, 7],
    &[0, 2, 4],
    &[1],
    &[4, 1, 9],
    &[2, 6, 4],
    &[3, 5],
    &[5, 3, 1],
    &[6, 8, 4],
    &[7],
    &[4, 7, 3],
    &[8, 0, 4], // 亥：壬(本) 甲(中) 戊(余，人元司令首段)
];

/// 人元司令分野（三命通会）：(天干, 主事天数)
pub const SILING: [&[(usize, u32)]; 12] = [
    &[(8, 10), (9, 20)],
    &[(9, 9), (7, 3), (5, 18)],
    &[(4, 7), (2, 7), (0, 16)],
    &[(0, 10), (1, 20)],
    &[(1, 9), (9, 3), (4, 18)],
    &[(4, 5), (6, 9), (2, 16)],
    &[(2, 10), (5, 9), (3, 11)],
    &[(3, 9), (1, 3), (5, 18)],
    &[(4, 7), (8, 7), (6, 16)],
    &[(6, 10), (7, 20)],
    &[(7, 9), (3, 3), (4, 18)],
    &[(4, 7), (0, 5), (8, 18)], // 亥：戊 7 / 甲 5 / 壬 18
];

pub const NAYIN: [&str; 30] = [
    "海中金", "炉中火", "大林木", "路旁土", "剑锋金", "山头火", "涧下水", "城头土", "白蜡金",
    "杨柳木", "泉中水", "屋上土", "霹雳火", "松柏木", "长流水", "沙中金", "山下火", "平地木",
    "壁上土", "金箔金", "覆灯火", "天河水", "大驿土", "钗钏金", "桑柘木", "大溪水", "沙中土",
    "天上火", "石榴木", "大海水",
];

pub const SHISHEN: [&str; 10] = [
    "比肩", "劫财", "食神", "伤官", "偏财", "正财", "七杀", "正官", "偏印", "正印",
];

pub const CHANGSHENG: [&str; 12] = [
    "长生", "沐浴", "冠带", "临官", "帝旺", "衰", "病", "死", "墓", "绝", "胎", "养",
];

/// 十干长生位（地支下标）
pub const CHANGSHENG_START: [usize; 10] = [11, 6, 2, 9, 2, 9, 5, 0, 8, 3];

pub fn gz_text(stem: usize, branch: usize) -> String {
    format!("{}{}", STEMS[stem % 10], BRANCHES[branch % 12])
}

pub fn gz_index(stem: usize, branch: usize) -> usize {
    let mut i = 0;
    while i < 60 {
        if i % 10 == stem % 10 && i % 12 == branch % 12 {
            return i;
        }
        i += 1;
    }
    0
}

pub fn index_to_gz(idx: usize) -> (usize, usize) {
    (idx % 10, idx % 12)
}

/// 十神：以日干论他干
pub fn shishen(day_stem: usize, other: usize) -> &'static str {
    let d = STEM_WX[day_stem % 10];
    let o = STEM_WX[other % 10];
    let rel = (o + 5 - d) % 5;
    let same = STEM_YANG[day_stem % 10] == STEM_YANG[other % 10];
    let base = match rel {
        0 => 0,
        1 => 2,
        2 => 4,
        3 => 6,
        _ => 8,
    };
    let k = if same { base } else { base + 1 };
    SHISHEN[k % 10]
}

/// 十二长生：某天干在某地支的状态
pub fn changsheng(stem: usize, branch: usize) -> &'static str {
    let start = CHANGSHENG_START[stem % 10];
    let step = if STEM_YANG[stem % 10] {
        (branch + 12 - start) % 12
    } else {
        (start + 12 - branch) % 12
    };
    CHANGSHENG[step % 12]
}

/// 旬空（空亡）两字
pub fn kongwang(gz_index: usize) -> String {
    // 旬首地支 = 所在旬第一个干支的地支
    let branch = ((gz_index / 10) * 10) % 12;
    let b1 = (branch + 10) % 12;
    let b2 = (branch + 11) % 12;
    format!("{}{}", BRANCHES[b1], BRANCHES[b2])
}

pub fn nayin(gz_index: usize) -> &'static str {
    NAYIN[(gz_index / 2) % 30]
}

/// 纳音五行
pub fn nayin_wuxing(gz_index: usize) -> &'static str {
    let n = nayin(gz_index);
    match n.chars().last() {
        Some('金') => "金",
        Some('木') => "木",
        Some('水') => "水",
        Some('火') => "火",
        Some('土') => "土",
        _ => "",
    }
}

/// 某地支在当日所处的人元司令天干（以出生日距节令天数计）
pub fn siling_stem(branch: usize, days_after_jie: f64) -> usize {
    let table = SILING[branch % 12];
    let mut acc = 0.0;
    for (stem, days) in table.iter() {
        acc += *days as f64;
        if days_after_jie < acc {
            return *stem;
        }
    }
    table.last().map(|x| x.0).unwrap_or(0)
}

/// 五行生克关系文字
pub fn wuxing_relation(day_stem: usize, other_stem: usize) -> &'static str {
    shishen(day_stem, other_stem)
}

/// 天干合化
pub fn stem_he(a: usize, b: usize) -> Option<&'static str> {
    let x = a % 10;
    let y = b % 10;
    let pair = (x.min(y), x.max(y));
    match pair {
        (0, 5) => Some("土"),
        (1, 6) => Some("金"),
        (2, 7) => Some("水"),
        (3, 8) => Some("木"),
        (4, 9) => Some("火"),
        _ => None,
    }
}

/// 地支六冲
pub fn branch_chong(a: usize, b: usize) -> bool {
    (a + 6) % 12 == b % 12
}

/// 地支六合
pub fn branch_he(a: usize, b: usize) -> bool {
    (a + b) % 12 == 1
}

/// 地支三合局
pub fn branch_sanhe(a: usize, b: usize) -> bool {
    let group = |x: usize| match x % 12 {
        8 | 0 | 4 => 0,  // 申子辰 水
        11 | 3 | 7 => 1, // 亥卯未 木
        2 | 6 | 10 => 2, // 寅午戌 火
        5 | 9 | 1 => 3,  // 巳酉丑 金
        _ => 9,
    };
    a != b && group(a) == group(b)
}

/// 地支相刑（简化：三刑与自刑）
pub fn branch_xing(a: usize, b: usize) -> bool {
    let pairs = [(2, 5), (5, 8), (8, 2), (1, 10), (10, 7), (7, 1), (0, 3), (3, 0)];
    pairs.contains(&(a % 12, b % 12)) || (a == b && matches!(a % 12, 4 | 6 | 9 | 11))
}

/// 地支相害
pub fn branch_hai(a: usize, b: usize) -> bool {
    (a + b) % 12 == 7
}
