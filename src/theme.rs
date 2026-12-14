//! 配色主题：由「主色 / 背景 / 点缀」三色种子推导整套界面色板

use eframe::egui::Color32;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy)]
pub struct Palette {
    pub name: &'static str,
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_inner: Color32,
    pub card_day: Color32,
    pub ctrl: Color32,
    pub ctrl_hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub gold: Color32,
    pub wx: [Color32; 5],
}

/// (名称, 主色 accent, 背景 bg, 点缀 gold)
const SEEDS: [(&str, u32, u32, u32); 12] = [
    ("墨夜", 0xBE4838, 0x110F0E, 0xCEA060),
    ("暖褐复古", 0x8B5E3C, 0xF5EFE6, 0xC9A227),
    ("墨绿黄铜", 0x2F4F3E, 0xEDE6D6, 0xB08D57),
    ("酒红米白", 0x7B2D3B, 0xF7F1E8, 0xD4A373),
    ("深紫霓虹", 0x7B2FF7, 0x0D0B1A, 0x00E5FF),
    ("午夜青橙", 0xFF6B4A, 0x101827, 0x39D5E5),
    ("电光玫红", 0xFF2E88, 0x141018, 0x7DF9FF),
    ("雾蓝岩灰", 0x6B8CAE, 0xF4F6F8, 0xC9A227),
    ("鼠尾草绿", 0x7A9A7E, 0xF3F5F0, 0xD9B48F),
    ("燕麦米杏", 0xC8A98A, 0xFAF6F0, 0x8B5E3C),
    ("克莱因蓝", 0x002FA7, 0xF7F7F2, 0xFFB300),
    ("番茄红靓蓝", 0xE63946, 0xFFF8F0, 0x457B9D),
];

static CUR: AtomicUsize = AtomicUsize::new(0);

const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
const BLACK: Color32 = Color32::from_rgb(0, 0, 0);

fn hex(v: u32) -> Color32 {
    Color32::from_rgb(((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8)
}

fn luma(c: Color32) -> f32 {
    (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn count() -> usize {
    SEEDS.len()
}

pub fn name(i: usize) -> &'static str {
    SEEDS[i.min(SEEDS.len() - 1)].0
}

pub fn index() -> usize {
    CUR.load(Ordering::Relaxed).min(SEEDS.len() - 1)
}

pub fn set(i: usize) {
    CUR.store(i.min(SEEDS.len() - 1), Ordering::Relaxed);
}

pub fn current() -> Palette {
    build(index())
}

pub fn build(i: usize) -> Palette {
    let (name, accent, bg, gold) = SEEDS[i.min(SEEDS.len() - 1)];
    let bg = hex(bg);
    let accent = hex(accent);
    let mut gold = hex(gold);
    let dark = luma(bg) < 0.45;

    let text = if dark { mix(bg, WHITE, 0.90) } else { mix(bg, BLACK, 0.84) };
    let muted = mix(text, bg, 0.42);
    let panel = mix(bg, text, if dark { 0.05 } else { 0.03 });
    let card = mix(bg, text, if dark { 0.09 } else { 0.05 });
    let card_inner = mix(bg, text, if dark { 0.045 } else { 0.025 });
    let card_day = mix(bg, accent, if dark { 0.26 } else { 0.16 });
    let ctrl = mix(bg, text, if dark { 0.14 } else { 0.09 });
    let ctrl_hover = mix(bg, text, if dark { 0.22 } else { 0.15 });
    let line = mix(bg, text, if dark { 0.18 } else { 0.14 });

    // 点缀色在浅色底上要压暗、在深色底上偶尔要提亮，保证可读
    if dark {
        if luma(gold) < 0.35 {
            gold = mix(gold, WHITE, 0.28);
        }
    } else if luma(gold) > 0.62 {
        gold = mix(gold, BLACK, 0.22);
    }

    let base = [
        Color32::from_rgb(78, 155, 104),  // 木
        Color32::from_rgb(200, 90, 74),   // 火
        Color32::from_rgb(176, 141, 87),  // 土
        Color32::from_rgb(206, 200, 186), // 金
        Color32::from_rgb(88, 126, 170),  // 水
    ];
    let mut wx = base;
    if !dark {
        wx[0] = mix(base[0], BLACK, 0.22);
        wx[1] = mix(base[1], BLACK, 0.18);
        wx[2] = mix(base[2], BLACK, 0.18);
        wx[3] = Color32::from_rgb(138, 130, 116);
        wx[4] = mix(base[4], BLACK, 0.16);
    }

    Palette {
        name,
        dark,
        bg,
        panel,
        card,
        card_inner,
        card_day,
        ctrl,
        ctrl_hover,
        line,
        text,
        muted,
        accent,
        on_accent: if luma(accent) > 0.58 {
            mix(bg, BLACK, 0.85)
        } else {
            mix(accent, WHITE, 0.94)
        },
        gold,
        wx,
    }
}

fn cfg_path() -> Option<std::path::PathBuf> {
    let dir = std::env::var("APPDATA")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())))?;
    let dir = dir.join("SizhuPaiPan");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join("theme.txt"))
}

/// 读取上次选择的主题；无配置文件时用默认「墨夜」
pub fn load() {
    if let Some(p) = cfg_path() {
        if let Ok(s) = std::fs::read_to_string(p) {
            if let Ok(v) = s.trim().parse::<usize>() {
                set(v);
            }
        }
    }
}

pub fn save(i: usize) {
    if let Some(p) = cfg_path() {
        let _ = std::fs::write(p, i.to_string());
    }
}
