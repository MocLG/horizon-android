//! A small, touch-first Android launcher surface.
//!
//! The native game, Microsoft account flow, installer, and touch-control
//! settings remain owned by the existing launcher. This module only changes
//! how those existing actions are presented on a phone.
use super::{install, update, Launcher, Page, P};
use super::draw::{Face, Rect, hex};
use super::ui::{CONTROL, Ui};

impl Launcher {
    pub(super) fn compact_layout(&mut self, ui: &mut Ui, (left, right): (f32, f32)) {
        let (w, h) = (ui.c.width, ui.c.height);
        let content = Rect::new(left, 0.0, w - left - right, h);

        // Keep the navigation deliberately small: account on the left,
        // settings on the right. The account flow itself is unchanged.
        ui.c.rect(Rect::new(0.0, 0.0, w, 56.0), 0.0, hex(P.page, 1.0));
        ui.text(left, 18.0, "Horizon", Face::Medium, 17.0, hex(P.ink, 1.0));

        let settings_label = if self.page == Page::Settings { "Back" } else { "Settings" };
        let settings_width = ui.button_width(settings_label).max(82.0);
        let settings_rect = Rect::new(content.right() - settings_width, 12.0, settings_width, CONTROL);
        if ui.button(settings_rect, settings_label, false, true) {
            self.page = if self.page == Page::Settings { Page::Play } else { Page::Settings };
            self.scroll = 0.0;
        }

        let account_width = 88.0;
        let account_rect = Rect::new(left + 82.0, 12.0, account_width, CONTROL);
        let account_label = if self.signed_in().is_some() { "Account ✓" } else { "Account" };
        if ui.button(account_rect, account_label, false, true) {
            if self.signed_in().is_some() {
                // The account row in Settings exposes sign-out and account state.
                self.page = Page::Settings;
                self.scroll = 0.0;
            } else {
                self.start_sign_in();
            }
        }

        if self.page == Page::Settings {
            let page_h = self.settings_page(ui, content, 76.0 + self.scroll);
            let overflow = (page_h - h + 24.0).max(0.0);
            self.scroll = self.scroll.max(-overflow);
        } else {
            self.home_profile(ui, content);
        }

        if let Some(sign_in) = &self.sign_in {
            let state = sign_in.state();
            self.sign_in_dialog(ui, state);
        }
    }

    fn home_profile(&mut self, ui: &mut Ui, content: Rect) {
        let x = content.x;
        let width = content.w;
        let top = 82.0;
        let card_height = 190.0_f32.min((ui.c.height - top - 28.0).max(150.0));
        let card = Rect::new(x, top, width, card_height);
        ui.c.rect(card, 18.0, hex(P.surface, 1.0));

        ui.text(x + 22.0, top + 22.0, "LAUNCHER PROFILE", Face::Medium, 11.0, hex(P.muted, 1.0));
        ui.text(x + 22.0, top + 54.0, "Horizon", Face::Medium, 34.0, hex(P.ink, 1.0));
        let version = format!("Minecraft Java {} · Rust edition", horizon_core::VANILLA_VERSION);
        ui.text(x + 22.0, top + 82.0, &version, Face::Regular, 14.0, hex(P.ink_soft, 1.0));

        let status = if self.busy() {
            "Preparing Horizon…"
        } else if self.paths.prepared() {
            "Ready to play"
        } else {
            "Setup required before the first launch"
        };
        ui.text(x + 22.0, top + 116.0, status, Face::Regular, 13.0, hex(P.muted, 1.0));

        let action_label = if self.paths.prepared() { "Play" } else { "Prepare" };
        let action_width = 132.0_f32.min((width - 44.0).max(92.0));
        let action = Rect::new(card.right() - action_width - 20.0, top + card_height - 58.0, action_width, 42.0);
        let enabled = !self.busy();
        if ui.button(action, action_label, true, enabled) {
            if self.paths.prepared() {
                match install::game_args(&self.paths) {
                    Ok(args) => self.play = Some(args),
                    Err(e) => self.error = Some(e),
                }
            } else {
                self.prepare();
            }
        }

        let account_line = match self.signed_in() {
            Some(account) => format!("Signed in as {}", account.name),
            None => "No Microsoft account connected".to_owned(),
        };
        ui.text(x + 2.0, top + card_height + 28.0, &account_line, Face::Regular, 13.0, hex(P.muted, 1.0));

        if let Some(crash) = self.crash.clone() {
            let row = Rect::new(x, top + card_height + 52.0, width, 42.0);
            let crash_label = ui.c.fit(&format!("Last session: {crash}"), Face::Regular, 12.0, (row.w - 84.0).max(40.0));
            ui.text(row.x, row.y + 12.0, &crash_label, Face::Regular, 12.0, hex(P.danger, 1.0));
            if ui.button(Rect::new(row.right() - 76.0, row.y + 3.0, 72.0, CONTROL), "Dismiss", false, true) {
                self.crash = None;
            }
        }

        let release = self.update.lock().unwrap().clone();
        if let Some(release) = release {
            let y = top + card_height + if self.crash.is_some() { 94.0 } else { 54.0 };
            let label = format!("Update available: {}", release.name);
            ui.text(x + 2.0, y + 8.0, &label, Face::Regular, 13.0, hex(P.ink_soft, 1.0));
            if ui.button(Rect::new(x + width - 104.0, y, 100.0, CONTROL), "Update", false, !self.busy()) {
                self.run("Updating", move |_, paths, log| update::install(&release, paths, log));
            }
        }

        let task_y = top + card_height + if self.crash.is_some() { 138.0 } else { 98.0 };
        self.task_and_error(ui, Rect::new(x, task_y, width, (ui.c.height - task_y).max(0.0)), task_y);
    }
}

