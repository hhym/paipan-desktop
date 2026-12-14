//! 界面层：egui 无边框暗色盘面（框架、字体、输入表单、布局调度）

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, RichText, Sense, Stroke, Vec2};

use crate::astro;
use crate::bazi::{self, BirthInput, CalendarKind, Chart};
use crate::ganzhi as gz;
use crate::widgets::{dayun_card, help_card, overview, pillars_table, shensha_card, terms_card, wuxing_card};
use std::sync::Arc;

// ── 配色（取自当前主题）──────────────────────────────
pub(crate) fn t() -> crate::theme::Palette {
    crate::theme::current()
}

pub(crate) fn wx_color(el: usize) -> Color32 {
    t().wx[el.min(4)]
}

pub(crate) fn kai(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("kai".into()))
}

pub(crate) fn prop(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

struct City {
    name: &'static str,
    lon: f64,
    lat: f64,
}

const CITIES: [City; 13] = [
    City { name: "北京", lon: 116.4074, lat: 39.9042 },
    City { name: "上海", lon: 121.4737, lat: 31.2304 },
    City { name: "广州", lon: 113.2644, lat: 23.1291 },
    City { name: "深圳", lon: 114.0579, lat: 22.5431 },
    City { name: "成都", lon: 104.0665, lat: 30.5723 },
    City { name: "重庆", lon: 106.5516, lat: 29.5630 },
    City { name: "西安", lon: 108.9398, lat: 34.3416 },
    City { name: "武汉", lon: 114.3055, lat: 30.5928 },
    City { name: "杭州", lon: 120.1551, lat: 30.2741 },
    City { name: "哈尔滨", lon: 126.5349, lat: 45.8038 },
    City { name: "白城", lon: 122.8411, lat: 45.6194 },
    City { name: "乌鲁木齐", lon: 87.6168, lat: 43.8256 },
    City { name: "梧州", lon: 111.2791, lat: 23.4769 },
];

pub struct App {
    input: BirthInput,
    last_input: Option<BirthInput>,
    chart: Option<Chart>,
    selected_dayun: usize,
    show_terms: bool,
    show_help: bool,
    theme_idx: usize,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 清掉上次运行持久化下来的滚动位置等界面状态，保证每次打开都从顶部开始
        cc.egui_ctx.memory_mut(|m| *m = Default::default());
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);
        let input = BirthInput::default();
        let chart = Some(bazi::compute(&input));
        Self {
            last_input: Some(input.clone()),
            input,
            chart,
            selected_dayun: 0,
            show_terms: false,
            show_help: false,
            theme_idx: crate::theme::index(),
        }
    }

    fn recompute(&mut self) {
        self.chart = Some(bazi::compute(&self.input));
        self.last_input = Some(self.input.clone());
        self.selected_dayun = 0;
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/msyh.ttc") {
        fonts
            .font_data
            .insert("cn".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
    } else if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/simhei.ttf") {
        fonts
            .font_data
            .insert("cn".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
    }

    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/simkai.ttf") {
        fonts
            .font_data
            .insert("kai_src".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.insert(
            FontFamily::Name("kai".into()),
            vec!["kai_src".to_owned(), "cn".to_owned()],
        );
    } else {
        fonts.families.insert(
            FontFamily::Name("kai".into()),
            vec!["cn".to_owned()],
        );
    }

    if fonts.font_data.contains_key("cn") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "cn".to_owned());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("cn".to_owned());
    }
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, kai(26.0)),
        (egui::TextStyle::Body, prop(14.5)),
        (egui::TextStyle::Button, prop(14.5)),
        (egui::TextStyle::Small, prop(12.0)),
        (egui::TextStyle::Monospace, prop(13.5)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.visuals = make_visuals();
    ctx.set_style(style);
}

fn make_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = t().bg;
    v.window_fill = t().panel;
    v.extreme_bg_color = t().card_inner;
    v.faint_bg_color = t().panel;
    v.override_text_color = Some(t().text);
    v.widgets.noninteractive.bg_fill = t().panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t().line);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t().muted);
    v.widgets.inactive.bg_fill = t().ctrl;
    v.widgets.inactive.weak_bg_fill = t().ctrl;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, t().line);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, t().text);
    v.widgets.hovered.bg_fill = t().ctrl_hover;
    v.widgets.hovered.weak_bg_fill = t().ctrl_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, t().gold.gamma_multiply(0.6));
    v.widgets.active.bg_fill = t().accent.gamma_multiply(0.85);
    v.widgets.active.weak_bg_fill = t().accent.gamma_multiply(0.85);
    v.widgets.active.bg_stroke = Stroke::new(1.0, t().accent);
    v.selection.bg_fill = t().accent.gamma_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0, t().text);
    v.window_stroke = Stroke::new(1.0, t().line);
    v.window_corner_radius = CornerRadius::same(10);
    v
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_input.as_ref() != Some(&self.input) {
            self.recompute();
        }

        self.top_bar(ctx);
        self.side_panel(ctx);
        self.main_area(ctx);
    }
}

impl App {
    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .exact_height(58.0)
            .frame(
                egui::Frame::none()
                    .fill(t().panel)
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(4), t().accent);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "盘",
                        kai(19.0),
                        t().bg,
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("四柱排盘").font(kai(23.0)).color(t().gold));
                    ui.label(RichText::new("桌面版 · v0.2.1").size(12.0).color(t().muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("关于").clicked() {
                            self.show_help = !self.show_help;
                        }
                        if ui
                            .selectable_label(self.show_terms, "节气表")
                            .clicked()
                        {
                            self.show_terms = !self.show_terms;
                        }
                        if let Some(c) = &self.chart {
                            if ui.button("复制盘面").clicked() {
                                ctx.copy_text(c.to_text());
                            }
                        }
                        let theme_name = crate::theme::name(self.theme_idx);
                        if ui
                            .button(format!("{} ›", theme_name))
                            .on_hover_text("点击切换下一个配色主题")
                            .clicked()
                        {
                            let next = (self.theme_idx + 1) % crate::theme::count();
                            self.theme_idx = next;
                            crate::theme::set(next);
                            crate::theme::save(next);
                            setup_style(ctx);
                        }
                        ui.label(RichText::new("配色").size(12.0).color(t().muted));
                    });
                });
            });
    }

    fn side_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("input")
            .exact_width(316.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(t().panel)
                    .inner_margin(egui::Margin::symmetric(16, 14)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.input_form(ui);
                    });
            });
    }

    fn input_form(&mut self, ui: &mut egui::Ui) {
        section(ui, "历法");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.input.calendar, CalendarKind::Solar, "公历");
            ui.selectable_value(&mut self.input.calendar, CalendarKind::Lunar, "农历");
        });
        ui.add_space(8.0);

        section(ui, "出生时间");
        ui.horizontal(|ui| {
            ui.label(RichText::new("年").color(t().muted));
            ui.add(
                egui::DragValue::new(&mut self.input.year)
                    .clamp_range(1900..=2100)
                    .speed(1.0),
            );
            ui.label(RichText::new("月").color(t().muted));
            ui.add(egui::DragValue::new(&mut self.input.month).clamp_range(1..=12));
            ui.label(RichText::new("日").color(t().muted));
            let max_day = if self.input.calendar == CalendarKind::Lunar {
                30
            } else {
                days_in_month(self.input.year, self.input.month)
            };
            ui.add(egui::DragValue::new(&mut self.input.day).clamp_range(1..=max_day));
        });

        if self.input.calendar == CalendarKind::Lunar {
            ui.horizontal(|ui| {
                let leap = crate::lunar::leap_month_of(self.input.year);
                match leap {
                    Some(m) => {
                        ui.checkbox(&mut self.input.lunar_leap, format!("闰{}月", num_cn(m)));
                    }
                    None => {
                        self.input.lunar_leap = false;
                        ui.label(RichText::new("本年无闰月").size(12.0).color(t().muted));
                    }
                }
                if let Some(lu) = crate::lunar::lunar_to_solar(
                    self.input.year,
                    self.input.month,
                    self.input.lunar_leap,
                    self.input.day,
                ) {
                    let c = astro::civil_from_jd(lu);
                    ui.label(
                        RichText::new(format!("→ {:02}-{:02}", c.month, c.day))
                            .size(12.0)
                            .color(t().gold),
                    );
                }
            });
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new("时").color(t().muted));
            ui.add(egui::DragValue::new(&mut self.input.hour).clamp_range(0..=23));
            ui.label(RichText::new("分").color(t().muted));
            ui.add(egui::DragValue::new(&mut self.input.minute).clamp_range(0..=59));
            ui.label(
                RichText::new(hour_branch_hint(self.input.hour, self.input.minute))
                    .size(12.5)
                    .color(t().gold),
            );
        });

        ui.add_space(8.0);
        section(ui, "性别");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.input.male, true, "男");
            ui.selectable_value(&mut self.input.male, false, "女");
        });

        ui.add_space(8.0);
        section(ui, "出生地");

        let mut picked: Option<usize> = None;
        egui::ComboBox::from_id_source("city")
            .width(268.0)
            .selected_text(
                CITIES
                    .iter()
                    .find(|c| (c.lon - self.input.longitude).abs() < 0.001)
                    .map(|c| c.name.to_string())
                    .unwrap_or_else(|| "自定义".to_string()),
            )
            .show_ui(ui, |ui| {
                for (i, c) in CITIES.iter().enumerate() {
                    if ui
                        .selectable_label(
                            (c.lon - self.input.longitude).abs() < 0.001,
                            format!("{}（{:.2}°E / {:.2}°N）", c.name, c.lon, c.lat),
                        )
                        .clicked()
                    {
                        picked = Some(i);
                    }
                }
            });
        if let Some(i) = picked {
            self.input.longitude = CITIES[i].lon;
            self.input.latitude = CITIES[i].lat;
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new("经度").color(t().muted));
            ui.add(
                egui::DragValue::new(&mut self.input.longitude)
                    .speed(0.01)
                    .clamp_range(73.0..=136.0)
                    .suffix("°E")
                    .fixed_decimals(2),
            );
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("纬度").color(t().muted));
            ui.add(
                egui::DragValue::new(&mut self.input.latitude)
                    .speed(0.01)
                    .clamp_range(3.0..=54.0)
                    .suffix("°N")
                    .fixed_decimals(2),
            );
        });

        ui.add_space(8.0);
        section(ui, "流派与口径");
        ui.checkbox(&mut self.input.true_solar, "使用真太阳时");
        ui.checkbox(&mut self.input.late_zi_next_day, "晚子时（23:00 后）算次日");

        ui.add_space(12.0);
        if ui
            .add_sized(
                [268.0, 34.0],
                egui::Button::new(
                    RichText::new("重新排盘")
                        .font(kai(16.0))
                        .color(t().on_accent),
                )
                .fill(t().accent.gamma_multiply(0.95)),
            )
            .clicked()
        {
            self.recompute();
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("改参数即时重排，无需手动点击")
                .size(11.5)
                .color(t().muted),
        );
    }

    fn main_area(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(t().bg).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.show_help {
                            help_card(ui);
                            ui.add_space(10.0);
                        }
                        let chart = match &self.chart {
                            Some(c) => c,
                            None => return,
                        };
                        overview(ui, chart);
                        ui.add_space(10.0);
                        let avail = ui.available_width() - 14.0;
                        let left_w = avail * 0.58;
                        let right_w = avail - left_w - 12.0;
                        ui.horizontal_top(|ui| {
                            pillars_table(ui, chart, left_w);
                            ui.add_space(10.0);
                            shensha_card(ui, chart, right_w);
                        });
                        ui.add_space(10.0);
                        wuxing_card(ui, chart);
                        ui.add_space(10.0);
                        let mut sel = self.selected_dayun;
                        dayun_card(ui, chart, &mut sel);
                        self.selected_dayun = sel;
                        if self.show_terms {
                            ui.add_space(10.0);
                            terms_card(ui, chart);
                        }
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new(
                                "节气与朔望依 VSOP87D 太阳黄经序列推算，交接时刻误差在秒级；神煞依《三命通会》《渊海子平》校对。",
                            )
                            .size(11.0)
                            .color(t().muted),
                        );
                    });
            });
    }
}

// ── 容器与表单辅助 ──────────────────────────────────

fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(11.5).color(t().muted));
}

pub(crate) fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(t().card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0, t().line))
        .inner_margin(egui::Margin::same(14))
}

pub(crate) fn card_w(ui: &mut egui::Ui, title: &str, width: f32, body: impl FnOnce(&mut egui::Ui)) {
    let w = (width - 30.0).max(160.0);
    card_frame().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(kai(15.0)).color(t().gold));
            });
            ui.add_space(8.0);
            body(ui);
        });
    });
}

pub(crate) fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    let w = (ui.available_width().min(ui.max_rect().width()) - 30.0).max(200.0);
    card_frame().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(kai(15.0)).color(t().gold));
            });
            ui.add_space(8.0);
            body(ui);
        });
    });
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

fn num_cn(n: u32) -> &'static str {
    match n {
        1 => "一",
        2 => "二",
        3 => "三",
        4 => "四",
        5 => "五",
        6 => "六",
        7 => "七",
        8 => "八",
        9 => "九",
        10 => "十",
        11 => "冬",
        _ => "腊",
    }
}

fn hour_branch_hint(h: u32, m: u32) -> String {
    let hf = h as f64 + m as f64 / 60.0;
    let b = (((hf + 1.0) / 2.0).floor() as i64 % 12) as usize;
    format!("{}时", gz::BRANCHES[b])
}
