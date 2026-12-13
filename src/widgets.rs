//! 盘面组件：四柱卡、详盘表、五行、神煞、大运流年、节气表

use eframe::egui;
use egui::{Align2, Color32, RichText, Sense, Stroke, Vec2};

use crate::bazi::{Chart, Pillar};
use crate::ganzhi as gz;
use crate::ui::{card, card_frame, card_w, kai, prop, wx_color, ACCENT, CARD_DAY, GOLD, LINE, MUTED, TEXT};

pub fn help_card(ui: &mut egui::Ui) {
    card(ui, "关于本程序", |ui| {
        ui.label(
            RichText::new(
                "· 完全离线运行，不联网、不写注册表、不采集任何信息。\n\
                 · 排盘以节气定年月、以真太阳时定时，日柱按儒略日推算。\n\
                 · 神煞后缀标注起例来源：年干 / 年支 / 日干 / 日支 / 月支。\n\
                 · 数据仅存于内存，关闭即清空；点「复制盘面」可自行留存。",
            )
            .size(13.0)
            .color(TEXT),
        );
    });
}

pub fn overview(ui: &mut egui::Ui, c: &Chart) {
    card_frame().show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for (i, p) in c.pillars.iter().enumerate() {
                pillar_box(ui, p, ["年柱", "月柱", "日柱", "时柱"][i], i == 2);
                if i < 3 {
                    ui.add_space(6.0);
                }
            }
            ui.add_space(22.0);
            ui.vertical(|ui| {
                let wx_names = ["木", "火", "土", "金", "水"];
                let dm_wx = gz::STEM_WX[c.day_master];
                ui.label(
                    RichText::new(format!(
                        "日主 {}（{}）",
                        gz::STEMS[c.day_master], wx_names[dm_wx]
                    ))
                    .font(kai(17.0))
                    .color(wx_color(dm_wx)),
                );
                ui.add_space(4.0);
                let weekday = ["日", "一", "二", "三", "四", "五", "六"]
                    [c.solar.weekday() as usize];
                kv(ui, "公历", &format!("{} 星期{}", c.solar.stamp(), weekday));
                kv(ui, "农历", &format!("{} · 属{}", c.lunar_text, c.shengxiao));
                if let Some(t) = c.solar_true {
                    kv(
                        ui,
                        "真太阳",
                        &format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second as i32),
                    );
                }
                kv(ui, "月令", &c.jieqi_month);
                kv(
                    ui,
                    "节气",
                    &format!(
                        "{} 后 {:.1} 天 / 距 {} 尚有 {:.1} 天",
                        c.prev_jie.0, c.days_prev_jie, c.next_jie.0, c.days_next_jie
                    ),
                );
                kv(
                    ui,
                    "起运",
                    &format!("{} · {}", c.start_age_text, c.start_date_text),
                );
            });
        });
    });
}

fn kv(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [46.0, 16.0],
            egui::Label::new(RichText::new(k).size(12.0).color(MUTED)),
        );
        ui.label(RichText::new(v).size(12.5).color(TEXT));
    });
}

fn pillar_box(ui: &mut egui::Ui, p: &Pillar, label: &str, is_day: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(88.0, 146.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(8),
        if is_day {
            CARD_DAY
        } else {
            Color32::from_rgb(29, 26, 23)
        },
    );
    if is_day {
        painter.rect_stroke(
            rect,
            egui::CornerRadius::same(8),
            Stroke::new(1.0, ACCENT.gamma_multiply(0.55)),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 12.0),
        Align2::CENTER_CENTER,
        label,
        prop(11.5),
        MUTED,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 20.0),
        Align2::CENTER_TOP,
        gz::STEMS[p.stem],
        kai(34.0),
        wx_color(gz::STEM_WX[p.stem]),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 64.0),
        Align2::CENTER_TOP,
        gz::BRANCHES[p.branch],
        kai(34.0),
        wx_color(gz::BRANCH_WX[p.branch]),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() - 24.0),
        Align2::CENTER_CENTER,
        &p.ten_god,
        prop(12.0),
        if is_day { GOLD } else { MUTED },
    );
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() - 9.0),
        Align2::CENTER_CENTER,
        &p.nayin,
        prop(10.5),
        MUTED.gamma_multiply(0.85),
    );
}

pub fn pillars_table(ui: &mut egui::Ui, c: &Chart, width: f32) {
    card_w(ui, "四柱详盘", width, |ui| {
        let col_w = (((width - 30.0) - 44.0) / 5.0).max(76.0);
        egui::Grid::new("pillar_grid")
            .num_columns(5)
            .spacing([10.0, 6.0])
            .min_col_width(col_w)
            .show(ui, |ui| {
                ui.label(RichText::new("").size(12.0));
                for (i, p) in c.pillars.iter().enumerate() {
                    let head = ["年柱", "月柱", "日柱", "时柱"][i];
                    ui.label(
                        RichText::new(format!("{} {}", head, p.gz))
                            .size(12.5)
                            .color(if i == 2 { GOLD } else { MUTED }),
                    );
                }
                ui.end_row();

                row_label(ui, "天干");
                for p in c.pillars.iter() {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            gz::STEMS[p.stem],
                            gz::WUXING[gz::STEM_WX[p.stem]]
                        ))
                        .size(15.0)
                        .color(wx_color(gz::STEM_WX[p.stem])),
                    );
                }
                ui.end_row();

                row_label(ui, "地支");
                for p in c.pillars.iter() {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            gz::BRANCHES[p.branch],
                            gz::WUXING[gz::BRANCH_WX[p.branch]]
                        ))
                        .size(15.0)
                        .color(wx_color(gz::BRANCH_WX[p.branch])),
                    );
                }
                ui.end_row();

                row_label(ui, "藏干");
                for p in c.pillars.iter() {
                    ui.vertical(|ui| {
                        for h in &p.hidden {
                            let txt = format!(
                                "{}{}{}",
                                gz::STEMS[h.stem],
                                h.ten_god,
                                if h.siling { " ●" } else { "" }
                            );
                            ui.label(
                                RichText::new(txt)
                                    .size(12.0)
                                    .color(if h.siling { GOLD } else { TEXT }),
                            );
                        }
                    });
                }
                ui.end_row();

                row_label(ui, "星运");
                for p in c.pillars.iter() {
                    ui.label(RichText::new(&p.xingyun).size(12.5).color(TEXT));
                }
                ui.end_row();

                row_label(ui, "自坐");
                for p in c.pillars.iter() {
                    ui.label(RichText::new(&p.zizuo).size(12.5).color(TEXT));
                }
                ui.end_row();

                row_label(ui, "空亡");
                for p in c.pillars.iter() {
                    ui.label(RichText::new(&p.kongwang).size(12.5).color(MUTED));
                }
                ui.end_row();

                row_label(ui, "纳音");
                for p in c.pillars.iter() {
                    ui.label(RichText::new(&p.nayin).size(12.0).color(MUTED));
                }
                ui.end_row();

                row_label(ui, "神煞");
                for p in c.pillars.iter() {
                    ui.vertical(|ui| {
                        if p.shensha.is_empty() {
                            ui.label(RichText::new("—").size(12.0).color(MUTED));
                        }
                        for s in &p.shensha {
                            ui.label(
                                RichText::new(format!("{}·{}", s.name, s.source_text()))
                                    .size(11.5)
                                    .color(if s.name.contains("贵人") || s.name.contains("禄") {
                                        GOLD
                                    } else {
                                        TEXT
                                    }),
                            );
                        }
                    });
                }
                ui.end_row();
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "胎元 {} ┃ 年柱旬空 {} ┃ 日柱旬空 {} ┃ 大运{}排",
                c.taiyuan,
                c.kongwang_year,
                c.kongwang_day,
                if c.shun { "顺" } else { "逆" }
            ))
            .size(11.5)
            .color(MUTED),
        );
    });
}

fn row_label(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(11.5).color(MUTED));
}

pub fn wuxing_card(ui: &mut egui::Ui, c: &Chart) {
    card(ui, "五行分布", |ui| {
        let total: f64 = c.wuxing.iter().sum();
        for el in 0..5 {
            let v = c.wuxing[el];
            ui.horizontal(|ui| {
                ui.add_sized(
                    [24.0, 18.0],
                    egui::Label::new(RichText::new(gz::WUXING[el]).size(13.0).color(wx_color(el))),
                );
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new((ui.available_width() - 96.0).clamp(60.0, 420.0), 12.0),
                    Sense::hover(),
                );
                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::same(6),
                    Color32::from_rgb(38, 33, 29),
                );
                let w = rect.width() * (v / total.max(1.0)) as f32;
                if w > 1.0 {
                    let bar = egui::Rect::from_min_size(rect.min, Vec2::new(w, rect.height()));
                    ui.painter()
                        .rect_filled(bar, egui::CornerRadius::same(6), wx_color(el));
                }
                ui.label(
                    RichText::new(format!("{:.0} · {:.0}%", v, v / total.max(1.0) * 100.0))
                        .size(11.5)
                        .color(MUTED),
                );
            });
        }
        ui.add_space(6.0);
        let mut hidden = Vec::new();
        for el in 0..5 {
            if c.wuxing_hidden[el] > 0.0 {
                hidden.push(format!("{}{:.0}", gz::WUXING[el], c.wuxing_hidden[el]));
            }
        }
        ui.label(
            RichText::new(format!("藏干计：{}", hidden.join("  ")))
                .size(11.5)
                .color(MUTED),
        );
    });
}

pub fn shensha_card(ui: &mut egui::Ui, c: &Chart, width: f32) {
    card_w(ui, "神煞一览", width, |ui| {
        let names = ["年柱", "月柱", "日柱", "时柱"];
        for (i, p) in c.pillars.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(names[i]).size(11.5).color(MUTED));
                if p.shensha.is_empty() {
                    ui.label(RichText::new("—").size(11.5).color(MUTED));
                }
                for s in &p.shensha {
                    ui.label(
                        RichText::new(format!("{}·{}", s.name, s.source_text()))
                            .size(11.5)
                            .color(if s.name.contains("贵人") { GOLD } else { TEXT }),
                    );
                }
            });
        }
        ui.add_space(2.0);
    });
}

pub fn dayun_card(ui: &mut egui::Ui, c: &Chart, selected: &mut usize) {
    card(ui, "大运流年", |ui| {
        egui::ScrollArea::horizontal()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, d) in c.dayun.iter().enumerate() {
                        let is_sel = *selected == i;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(74.0, 84.0), Sense::click());
                        let bg = if is_sel {
                            ACCENT.gamma_multiply(0.35)
                        } else {
                            Color32::from_rgb(29, 26, 23)
                        };
                        let p = ui.painter();
                        p.rect_filled(rect, egui::CornerRadius::same(7), bg);
                        p.rect_stroke(
                            rect,
                            egui::CornerRadius::same(7),
                            Stroke::new(1.0, if is_sel { ACCENT } else { LINE }),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(rect.center().x, rect.top() + 8.0),
                            Align2::CENTER_TOP,
                            &d.gz,
                            kai(19.0),
                            if is_sel { Color32::WHITE } else { TEXT },
                        );
                        p.text(
                            egui::pos2(rect.center().x, rect.top() + 42.0),
                            Align2::CENTER_TOP,
                            &d.ten_god,
                            prop(11.0),
                            MUTED,
                        );
                        p.text(
                            egui::pos2(rect.center().x, rect.top() + 58.0),
                            Align2::CENTER_TOP,
                            format!("{}岁 · {}", d.start_age, d.start_year),
                            prop(10.5),
                            MUTED,
                        );
                        if resp.clicked() {
                            *selected = i;
                        }
                    }
                });
            });

        ui.add_space(8.0);
        if let Some(d) = c.dayun.get(*selected) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (y, g) in d.liunian.iter() {
                    let head = g.chars().next().unwrap_or('?');
                    let stem_idx = gz::STEMS
                        .iter()
                        .position(|s| s.chars().next() == Some(head))
                        .unwrap_or(0);
                    ui.vertical(|ui| {
                        ui.add_sized(
                            [26.0, 14.0],
                            egui::Label::new(RichText::new(format!("{}", y)).size(10.5).color(MUTED)),
                        );
                        ui.label(
                            RichText::new(g)
                                .font(kai(15.0))
                                .color(wx_color(gz::STEM_WX[stem_idx])),
                        );
                    });
                }
            });
        }
    });
}

pub fn terms_card(ui: &mut egui::Ui, c: &Chart) {
    card(ui, "当年节气", |ui| {
        egui::Grid::new("terms")
            .num_columns(4)
            .spacing([16.0, 5.0])
            .show(ui, |ui| {
                for (i, (name, t)) in c.terms.iter().enumerate() {
                    ui.label(
                        RichText::new(format!(
                            "{}  {:02}-{:02} {:02}:{:02}",
                            name, t.month, t.day, t.hour, t.minute
                        ))
                        .size(12.0)
                        .color(if i % 2 == 0 { TEXT } else { MUTED }),
                    );
                    if (i + 1) % 4 == 0 {
                        ui.end_row();
                    }
                }
            });
    });
}
