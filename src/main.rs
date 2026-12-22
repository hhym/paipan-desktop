#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// 历法/干支/神煞模块保留了一批备查算法与字段（六冲六合、纳音五行、月份天数等），
// 暂时未全部接到界面上，统一在此放行 dead_code，避免编译告警噪声掩盖真实问题。
#![allow(dead_code)]

mod astro;
mod bazi;
mod ganzhi;
mod lunar;
mod shensha;
mod theme;
mod ui;
mod widgets;

use bazi::{BirthInput, CalendarKind};

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();

    // 命令行：--terms <年>  输出当年二十四节气（北京时间）
    if args.len() >= 3 && args[1] == "--terms" {
        let year: i32 = args[2].parse().unwrap_or(2024);
        for i in 0..24 {
            let jd = astro::term_jd_ut(year, i) + 8.0 / 24.0;
            let c = astro::civil_from_jd(jd);
            println!(
                "{:<4} {:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                astro::TERM_NAMES[i],
                c.year,
                c.month,
                c.day,
                c.hour,
                c.minute,
                c.second as i32
            );
        }
        return Ok(());
    }

    // 命令行：--text <年> <月> <日> <时> <分> [经度]  输出盘面文本
    if args.len() >= 7 && args[1] == "--text" {
        let mut input = BirthInput {
            calendar: CalendarKind::Solar,
            year: args[2].parse().unwrap_or(1990),
            month: args[3].parse().unwrap_or(1),
            day: args[4].parse().unwrap_or(1),
            hour: args[5].parse().unwrap_or(0),
            minute: args[6].parse().unwrap_or(0),
            ..Default::default()
        };
        if args.len() >= 8 {
            input.longitude = args[7].parse().unwrap_or(116.4074);
        }
        let c = bazi::compute(&input);
        println!("{}", c.to_text());
        return Ok(());
    }

    // 命令行：--lunar <年> <月> <日> [leap]  农历转公历
    if args.len() >= 5 && args[1] == "--lunar" {
        let y: i32 = args[2].parse().unwrap_or(2024);
        let m: u32 = args[3].parse().unwrap_or(1);
        let d: u32 = args[4].parse().unwrap_or(1);
        let leap = args.len() >= 6 && args[5] == "leap";
        match lunar::lunar_to_solar(y, m, leap, d) {
            Some(jd) => {
                let c = astro::civil_from_jd(jd);
                println!(
                    "农历 {}-{}{}-{} -> {:04}-{:02}-{:02}",
                    y,
                    if leap { "闰" } else { "" },
                    m,
                    d,
                    c.year,
                    c.month,
                    c.day
                );
            }
            None => println!("无此农历日期"),
        }
        return Ok(());
    }

    theme::load();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 920.0])
            .with_min_inner_size([1120.0, 700.0])
            .with_title("四柱排盘 · 桌面版"),
        ..Default::default()
    };

    eframe::run_native(
        "paipan-desktop",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}
