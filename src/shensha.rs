//! 神煞：按年干、年支、日干、日支、月支分别起例，并标注来源

#[derive(Clone, Debug)]
pub struct ShenSha {
    pub name: &'static str,
    /// 起例来源：Y=年干 y=年支 D=日干 d=日支 m=月支 p=日柱
    pub source: char,
    /// 命中的柱：0=年 1=月 2=日 3=时
    pub pillar: usize,
}

impl ShenSha {
    pub fn source_text(&self) -> &'static str {
        match self.source {
            'Y' => "年干",
            'y' => "年支",
            'D' => "日干",
            'd' => "日支",
            'm' => "月支",
            'p' => "日柱",
            _ => "",
        }
    }

    pub fn tag(&self) -> String {
        format!("{}{}", self.name, self.source)
    }
}

fn hit_branch(
    out: &mut Vec<ShenSha>,
    name: &'static str,
    targets: &[usize],
    source: char,
    branches: &[usize; 4],
) {
    for (i, b) in branches.iter().enumerate() {
        if targets.contains(b) {
            out.push(ShenSha {
                name,
                source,
                pillar: i,
            });
        }
    }
}

fn hit_stem(
    out: &mut Vec<ShenSha>,
    name: &'static str,
    targets: &[usize],
    source: char,
    stems: &[usize; 4],
) {
    for (i, s) in stems.iter().enumerate() {
        if targets.contains(s) {
            out.push(ShenSha {
                name,
                source,
                pillar: i,
            });
        }
    }
}

pub fn compute(stems: &[usize; 4], branches: &[usize; 4]) -> Vec<ShenSha> {
    let mut out: Vec<ShenSha> = Vec::new();
    let ys = stems[0];
    let ds = stems[2];
    let yb = branches[0];
    let db = branches[2];
    let mb = branches[1];

    // 天乙贵人（日干、年干）
    let tianyi: &[usize] = match ds {
        0 | 4 | 6 => &[1, 7],
        1 | 5 => &[0, 8],
        2 | 3 => &[11, 9],
        7 => &[6, 2],
        _ => &[3, 5], // 壬癸：卯巳
    };
    hit_branch(&mut out, "天乙贵人", tianyi, 'D', branches);
    if ys != ds {
        let tianyi_y: &[usize] = match ys {
            0 | 4 | 6 => &[1, 7],
            1 | 5 => &[0, 8],
            2 | 3 => &[11, 9],
            7 => &[6, 2],
            _ => &[3, 5], // 壬癸：卯巳
        };
        hit_branch(&mut out, "天乙贵人", tianyi_y, 'Y', branches);
    }

    // 太极贵人（日干）
    let taiji: &[usize] = match ds {
        0 | 1 => &[0, 6],
        2 | 3 => &[3, 9],
        4 | 5 => &[4, 10, 1, 7],
        6 | 7 => &[2, 11],
        _ => &[5, 8],
    };
    hit_branch(&mut out, "太极贵人", taiji, 'D', branches);

    // 文昌（日干）
    let wenchang: &[usize] = match ds {
        0 => &[5],
        1 => &[6],
        2 | 4 => &[8],
        3 | 5 => &[9],
        6 => &[11],
        7 => &[0],
        8 => &[2],
        _ => &[3],
    };
    hit_branch(&mut out, "文昌", wenchang, 'D', branches);

    // 禄神（日干）
    let lu: &[usize] = match ds {
        0 => &[2],
        1 => &[3],
        2 | 4 => &[5],
        3 | 5 => &[6],
        6 => &[8],
        7 => &[9],
        8 => &[11],
        _ => &[0],
    };
    hit_branch(&mut out, "禄神", lu, 'D', branches);

    // 羊刃（日干）
    let yangren: &[usize] = match ds {
        0 => &[3],
        1 => &[2],
        2 | 4 => &[6],
        3 | 5 => &[5],
        6 => &[9],
        7 => &[8],
        8 => &[0],
        _ => &[11],
    };
    hit_branch(&mut out, "羊刃", yangren, 'D', branches);

    // 金舆（日干）
    let jinyu: &[usize] = match ds {
        0 => &[4],
        1 => &[5],
        2 | 4 => &[7],
        3 | 5 => &[8],
        6 => &[10],
        7 => &[11],
        8 => &[1],
        _ => &[2],
    };
    hit_branch(&mut out, "金舆", jinyu, 'D', branches);

    // 三合局类：驿马、桃花、华盖、将星、劫煞、灾煞、亡神
    let group = |b: usize| -> usize {
        match b % 12 {
            8 | 0 | 4 => 0,
            2 | 6 | 10 => 1,
            5 | 9 | 1 => 2,
            _ => 3,
        }
    };
    let yima = [2usize, 8, 11, 5];
    let taohua = [9usize, 3, 6, 0];
    let huagai = [4usize, 10, 1, 7];
    let jiangxing = [0usize, 6, 9, 3];
    let jiesha = [5usize, 11, 2, 8];
    let zaisha = [6usize, 0, 3, 9];
    let wangshen = [11usize, 5, 8, 2];

    for (tag, src, b) in [('y', 'y', yb), ('d', 'd', db)] {
        let _ = tag;
        let g = group(b);
        hit_branch(&mut out, "驿马", &[yima[g]], src, branches);
        hit_branch(&mut out, "桃花", &[taohua[g]], src, branches);
        hit_branch(&mut out, "华盖", &[huagai[g]], src, branches);
        hit_branch(&mut out, "将星", &[jiangxing[g]], src, branches);
        hit_branch(&mut out, "劫煞", &[jiesha[g]], src, branches);
        hit_branch(&mut out, "灾煞", &[zaisha[g]], src, branches);
        hit_branch(&mut out, "亡神", &[wangshen[g]], src, branches);
    }

    // 孤辰、寡宿（年支）
    let guchen: usize = match yb {
        11 | 0 | 1 => 2,
        2 | 3 | 4 => 5,
        5 | 6 | 7 => 8,
        _ => 11,
    };
    let guasu: usize = match yb {
        11 | 0 | 1 => 10,
        2 | 3 | 4 => 1,
        5 | 6 | 7 => 4,
        _ => 7,
    };
    hit_branch(&mut out, "孤辰", &[guchen], 'y', branches);
    hit_branch(&mut out, "寡宿", &[guasu], 'y', branches);

    // 红鸾、天喜（年支）
    let hongluan = (3 + 12 - yb) % 12;
    let tianxi = (hongluan + 6) % 12;
    hit_branch(&mut out, "红鸾", &[hongluan], 'y', branches);
    hit_branch(&mut out, "天喜", &[tianxi], 'y', branches);

    // 天医（月支前一位）
    let tianyi_doc = (mb + 11) % 12;
    hit_branch(&mut out, "天医", &[tianyi_doc], 'm', branches);

    // 月德（月支）
    let yuede_stem: usize = match mb {
        2 | 6 | 10 => 2,
        8 | 0 | 4 => 8,
        11 | 3 | 7 => 0,
        _ => 6,
    };
    hit_stem(&mut out, "月德贵人", &[yuede_stem], 'm', stems);

    // 天德（月支）
    match mb {
        2 => hit_stem(&mut out, "天德贵人", &[3], 'm', stems),
        3 => hit_branch(&mut out, "天德贵人", &[8], 'm', branches),
        4 => hit_stem(&mut out, "天德贵人", &[8], 'm', stems),
        5 => hit_stem(&mut out, "天德贵人", &[7], 'm', stems),
        6 => hit_branch(&mut out, "天德贵人", &[11], 'm', branches),
        7 => hit_stem(&mut out, "天德贵人", &[0], 'm', stems),
        8 => hit_stem(&mut out, "天德贵人", &[9], 'm', stems),
        9 => hit_branch(&mut out, "天德贵人", &[2], 'm', branches),
        10 => hit_stem(&mut out, "天德贵人", &[2], 'm', stems),
        11 => hit_stem(&mut out, "天德贵人", &[1], 'm', stems),
        0 => hit_branch(&mut out, "天德贵人", &[5], 'm', branches),
        _ => hit_stem(&mut out, "天德贵人", &[6], 'm', stems),
    }

    // 日柱类
    let day_idx = crate::ganzhi::gz_index(stems[2], branches[2]);
    if [16usize, 46, 28, 34].contains(&day_idx) {
        out.push(ShenSha {
            name: "魁罡",
            source: 'p',
            pillar: 2,
        });
    }
    if [12usize, 13, 14, 27, 28, 29, 42, 43, 44, 57, 58, 59].contains(&day_idx) {
        out.push(ShenSha {
            name: "阴差阳错",
            source: 'p',
            pillar: 2,
        });
    }
    if [40usize, 41, 8, 32, 23, 16, 34, 17, 25, 55].contains(&day_idx) {
        out.push(ShenSha {
            name: "十恶大败",
            source: 'p',
            pillar: 2,
        });
    }

    // 去重（同名同源同柱只留一条）
    out.sort_by(|a, b| (a.pillar, a.name, a.source).cmp(&(b.pillar, b.name, b.source)));
    out.dedup_by(|a, b| a.pillar == b.pillar && a.name == b.name && a.source == b.source);
    out
}
