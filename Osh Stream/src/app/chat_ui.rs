//! The TikTok LIVE chat panel on the right of the preview: the live's chat read in the
//! background from the room's page (`tiktok::ChatJob`), one stable colour per person.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::TryRecvError;

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Sense, Stroke, vec2};

use super::theme::*;
use crate::i18n::tr;
use crate::tiktok::{ChatEvent, ChatJob, ChatMessage};

/// Width of the panel, in points.
pub(super) const PANEL_WIDTH: f32 = 300.0;
/// Messages kept in the log; older ones fall off.
const MAX_LINES: usize = 400;

/// What the panel is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ChatStatus {
    #[default]
    Idle,
    Connecting,
    Live,
    Stopped,
    MissingLink,
}

/// One chat line with the colour of its author.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChatLine {
    pub user: String,
    pub text: String,
    pub color: Color32,
}

/// The chat log, the reader in progress and the colours given to people.
pub(super) struct ChatUi {
    lines: VecDeque<ChatLine>,
    colors: HashMap<String, Color32>,
    job: Option<ChatJob>,
    status: ChatStatus,
    error: Option<String>,
}

impl Default for ChatUi {
    fn default() -> Self {
        Self {
            lines: VecDeque::new(),
            colors: HashMap::new(),
            job: None,
            status: ChatStatus::Idle,
            error: None,
        }
    }
}

impl ChatUi {
    /// Starts reading for a live TikTok stream; once stopped, waits for Reconnect.
    pub fn start_for_live(&mut self, share_url: Option<&str>, ctx: &egui::Context) {
        if self.job.is_some() || self.status == ChatStatus::Stopped {
            return;
        }
        match share_url.map(str::trim).filter(|url| !url.is_empty()) {
            Some(url) => self.start(url, ctx),
            None => self.status = ChatStatus::MissingLink,
        }
    }

    fn start(&mut self, share_url: &str, ctx: &egui::Context) {
        self.job = None;
        self.error = None;
        self.status = ChatStatus::Connecting;
        self.job = Some(ChatJob::start(share_url.to_owned(), ctx.clone()));
    }

    /// Reconnect from the panel: closes the old reader and opens a new one.
    pub fn reconnect(&mut self, share_url: Option<&str>, ctx: &egui::Context) {
        self.job = None;
        self.error = None;
        match share_url.map(str::trim).filter(|url| !url.is_empty()) {
            Some(url) => self.start(url, ctx),
            None => self.status = ChatStatus::MissingLink,
        }
    }

    /// Stops the reader but keeps the lines (the panel was hidden, or the browser is busy).
    pub fn stop(&mut self) {
        self.job = None;
        self.status = ChatStatus::Idle;
        self.error = None;
    }

    /// Stops the reader and forgets the last live's chat.
    pub fn reset(&mut self) {
        self.stop();
        self.lines.clear();
        self.colors.clear();
    }

    /// Takes the reader's events as they come.
    pub fn poll(&mut self) {
        let mut events = Vec::new();
        let mut finished = false;
        if let Some(job) = &self.job {
            loop {
                match job.rx.try_recv() {
                    Ok(event) => events.push(event),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        finished = true;
                        break;
                    }
                }
            }
        }
        for event in events {
            finished |= self.handle_event(event);
        }
        if finished {
            self.job = None;
            if self.status != ChatStatus::Stopped {
                self.status = ChatStatus::Stopped;
            }
        }
    }

    /// Applies one event; `true` when the reader is done.
    fn handle_event(&mut self, event: ChatEvent) -> bool {
        match event {
            ChatEvent::Connected => {
                self.status = ChatStatus::Live;
                self.error = None;
            }
            ChatEvent::Messages(messages) => {
                self.status = ChatStatus::Live;
                self.error = None;
                for message in messages {
                    self.push(message);
                }
            }
            ChatEvent::Stopped(reason) => {
                self.status = ChatStatus::Stopped;
                self.error = reason;
                return true;
            }
        }
        false
    }

    fn push(&mut self, message: ChatMessage) {
        let color = self.user_color(&message.user);
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(ChatLine {
            user: message.user,
            text: message.text,
            color,
        });
    }

    /// The person's colour, created once and reused: a hue from their name, moved on until it
    /// is not already taken, so different people stay apart.
    fn user_color(&mut self, user: &str) -> Color32 {
        if let Some(&color) = self.colors.get(user) {
            return color;
        }
        let mut hue = (fnv1a(user) % 360) as f32;
        let mut color = hue_color(hue);
        let mut tries = 0;
        while self.colors.values().any(|&used| used == color) && tries < 360 {
            hue = (hue + 137.508) % 360.0;
            color = hue_color(hue);
            tries += 1;
        }
        self.colors.insert(user.to_owned(), color);
        color
    }

    fn status_view(&self) -> (Color32, &'static str) {
        match self.status {
            ChatStatus::Connecting => (AMBER, tr!("Conectando…", "Connecting…")),
            ChatStatus::Live => (GREEN, "LIVE"),
            _ => (TEXT_FAINT, tr!("Detenido", "Stopped")),
        }
    }

    fn note(&self) -> Option<(String, Color32)> {
        match self.status {
            ChatStatus::Idle => Some((
                tr!(
                    "El chat aparecerá aquí cuando inicies una transmisión en vivo de TikTok.",
                    "Chat will appear here when you start a TikTok LIVE stream."
                )
                .to_owned(),
                TEXT_SECONDARY,
            )),
            ChatStatus::MissingLink => Some((
                tr!(
                    "El enlace de la sala de TikTok LIVE aún no está disponible.",
                    "The TikTok LIVE room link is not available yet."
                )
                .to_owned(),
                TEXT_SECONDARY,
            )),
            ChatStatus::Stopped => Some(match &self.error {
                Some(error) => (error.clone(), RED),
                None => (
                    tr!(
                        "El chat en vivo de TikTok se detuvo.",
                        "The TikTok LIVE chat stopped."
                    )
                    .to_owned(),
                    TEXT_SECONDARY,
                ),
            }),
            ChatStatus::Connecting | ChatStatus::Live => None,
        }
    }

    /// Draws the panel; `true` when Reconnect was clicked.
    pub fn show(&self, ui: &mut egui::Ui) -> bool {
        let mut reconnect = false;
        let width = ui.available_width();
        let header = egui::Frame::new()
            .fill(RAISED)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_width((width - 16.0).max(0.0));
                ui.label(
                    RichText::new(tr!("Chat en vivo de TikTok", "TikTok LIVE Chat"))
                        .strong()
                        .color(TEXT_SECONDARY),
                );
            });
        let line = header.response.rect;
        ui.painter().hline(
            line.x_range(),
            line.bottom() - 0.5,
            Stroke::new(1.0, HAIRLINE),
        );

        egui::Frame::new()
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_width((width - 16.0).max(0.0));
                ui.horizontal(|ui| {
                    let (color, label) = self.status_view();
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, color);
                    ui.label(RichText::new(label).small().color(TEXT_SECONDARY));
                    if matches!(self.status, ChatStatus::Live | ChatStatus::Stopped) {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button(tr!("Reconectar", "Reconnect")).clicked() {
                                reconnect = true;
                            }
                        });
                    }
                });
            });
        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("tiktok_chat")
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let inner = (ui.available_width() - 16.0).max(0.0);
                egui::Frame::new()
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.set_width(inner);
                        if let Some((note, color)) = self.note() {
                            ui.add(
                                egui::Label::new(RichText::new(note).small().color(color)).wrap(),
                            );
                            if !self.lines.is_empty() {
                                ui.add_space(4.0);
                            }
                        }
                        for line in &self.lines {
                            chat_line(ui, line);
                        }
                    });
            });
        reconnect
    }
}

/// One message: the name in its colour, the text in the body colour, wrapped together.
fn chat_line(ui: &mut egui::Ui, line: &ChatLine) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping::wrap_at_width(ui.available_width()),
        ..Default::default()
    };
    job.append(
        &line.user,
        0.0,
        egui::text::TextFormat::simple(font.clone(), line.color),
    );
    job.append(
        ": ",
        0.0,
        egui::text::TextFormat::simple(font.clone(), TEXT_SECONDARY),
    );
    job.append(&line.text, 0.0, egui::text::TextFormat::simple(font, TEXT));
    ui.add(egui::Label::new(job));
}

/// A small stable hash of a name.
fn fnv1a(text: &str) -> u32 {
    text.bytes().fold(2166136261u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(16777619)
    })
}

/// A readable pastel colour for a hue in degrees.
fn hue_color(hue: f32) -> Color32 {
    let (saturation, value) = (0.45, 0.95);
    let c = value * saturation;
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = value - c;
    Color32::from_rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_user_keeps_a_distinct_colour() {
        let mut chat = ChatUi::default();
        let names = [
            "alice", "bob", "carol", "dave", "erin", "frank", "grace", "heidi",
        ];
        let colors: Vec<Color32> = names.iter().map(|name| chat.user_color(name)).collect();
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(
                    colors[i], colors[j],
                    "{} and {} share a colour",
                    names[i], names[j]
                );
            }
        }
        assert_eq!(
            chat.user_color("alice"),
            colors[0],
            "the same user keeps their colour"
        );
    }

    #[test]
    fn chat_events_update_the_status_and_keep_a_bounded_log() {
        let mut chat = ChatUi::default();
        assert!(chat.note().is_some());
        assert!(!chat.handle_event(ChatEvent::Connected));
        assert_eq!(chat.status, ChatStatus::Live);
        assert!(chat.note().is_none());
        for n in 0..(MAX_LINES + 10) {
            chat.handle_event(ChatEvent::Messages(vec![ChatMessage {
                user: format!("u{}", n % 3),
                text: format!("message {n}"),
            }]));
        }
        assert_eq!(chat.lines.len(), MAX_LINES);
        assert_eq!(
            chat.lines.back().unwrap().text,
            format!("message {}", MAX_LINES + 9)
        );
        assert!(chat.handle_event(ChatEvent::Stopped(Some("gone".into()))));
        assert_eq!(chat.status, ChatStatus::Stopped);
        assert_eq!(chat.note().map(|(text, _)| text).as_deref(), Some("gone"));
    }
}
