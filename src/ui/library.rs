use super::{Action, COLOR_SURFACE, COLOR_TEXT_PRIMARY, COLOR_TEXT_SECONDARY, Icon};
use crate::LibraryChip;
use crate::backend::Card;
use crate::App;

fn selected_chip(ui: &mut egui::Ui, label: &str, selected: bool, actions: &mut Vec<Action>, chip: LibraryChip) {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .color(if selected { egui::Color32::BLACK } else { COLOR_TEXT_PRIMARY })
            .size(13.0),
    )
    .fill(if selected {
        COLOR_TEXT_PRIMARY
    } else {
        COLOR_SURFACE
    })
    .corner_radius(16);
    if ui.add(btn).clicked() {
        actions.push(Action::SetLibraryChip(chip));
    }
}

fn card_grid(ui: &mut egui::Ui, cards: &[Card], actions: &mut Vec<Action>) {
    // Outer central-panel scroll handles scrolling; just wrap.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(16.0, 16.0);
        for card in cards {
            super::draw_card(ui, card, actions);
        }
    });
}

pub fn draw_sign_in_dialog(ui: &mut egui::Ui, app: &mut App, actions: &mut Vec<Action>) {
    if !app.show_sign_in {
        return;
    }
    let mut open = true;
    egui::Window::new("Sign in")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .frame(
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(0x21, 0x21, 0x21))
                .corner_radius(8)
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ui.ctx(), |ui| {
            ui.set_width(380.0);
            ui.label(
                egui::RichText::new("Signed-in browser profiles")
                    .color(COLOR_TEXT_PRIMARY)
                    .size(13.0),
            );
            ui.add_space(8.0);
            if app.sign_in_scanning {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new("Scanning browsers…")
                            .color(COLOR_TEXT_SECONDARY)
                            .size(13.0),
                    );
                });
            } else {
                let mut any = false;
                for (idx, found) in app.sign_in_scan.iter().enumerate() {
                    if found.status.is_ok() {
                        any = true;
                        ui.horizontal(|ui| {
                            let use_btn = ui.add_enabled(!app.sign_in_busy, egui::Button::new("Use"));
                            if use_btn.clicked() {
                                actions.push(Action::SignInBrowser(idx));
                            }
                            ui.label(
                                egui::RichText::new(&found.profile.label)
                                    .color(COLOR_TEXT_PRIMARY)
                                    .size(13.0),
                            );
                        });
                    }
                }
                if !any {
                    ui.label(
                        egui::RichText::new("No browser profile is signed in to YouTube.")
                            .color(COLOR_TEXT_SECONDARY)
                            .size(13.0),
                    );
                }
                let skipped: Vec<_> = app
                    .sign_in_scan
                    .iter()
                    .filter(|r| !r.profile.blocked)
                    .filter_map(|r| r.status.as_ref().err().map(|e| (&r.profile.label, e)))
                    .collect();
                if !skipped.is_empty() {
                    egui::CollapsingHeader::new(
                        egui::RichText::new(format!("{} other profiles", skipped.len()))
                            .color(COLOR_TEXT_SECONDARY)
                            .size(12.0),
                    )
                    .id_salt("signin_skipped")
                    .default_open(!any)
                    .show(ui, |ui| {
                        for (label, err) in skipped {
                            ui.label(
                                egui::RichText::new(format!("{label}: {err}"))
                                    .color(COLOR_TEXT_SECONDARY)
                                    .size(12.0),
                            );
                        }
                    });
                }
                let blocked: Vec<_> = app
                    .sign_in_scan
                    .iter()
                    .filter(|r| r.profile.blocked)
                    .filter_map(|r| r.status.as_ref().err())
                    .collect();
                for err in &blocked {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(*err)
                            .color(egui::Color32::from_rgb(0xFF, 0x80, 0x80))
                            .size(13.0),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!app.sign_in_busy, egui::Button::new("Scan again")).clicked() {
                        actions.push(Action::ScanBrowsers);
                    }
                    if !blocked.is_empty() && ui.button("Open System Settings").clicked() {
                        let _ = std::process::Command::new("open").arg(crate::auth::FILES_AND_FOLDERS_URL).spawn();
                    }
                });
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("cookies.txt file path")
                    .color(COLOR_TEXT_PRIMARY)
                    .size(13.0),
            );
            ui.add_enabled(
                !app.sign_in_busy,
                egui::TextEdit::singleline(&mut app.sign_in_file)
                    .hint_text("~/.config/ytmfast/cookies.txt")
                    .desired_width(360.0),
            );
            ui.add_space(8.0);
            let use_file = ui.add_enabled(
                !app.sign_in_busy && !app.sign_in_file.trim().is_empty(),
                egui::Button::new("Use file"),
            );
            if use_file.clicked() {
                actions.push(Action::SignInFile(app.sign_in_file.trim().to_string()));
            }

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Cookies are stored locally in ~/.config/ytmfast/cookies.txt (0600).",
                )
                .color(COLOR_TEXT_SECONDARY)
                .size(12.0),
            );

            if app.sign_in_busy {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new("Signing in…")
                            .color(COLOR_TEXT_SECONDARY)
                            .size(13.0),
                    );
                });
            }
            if let Some(err) = &app.auth_error {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(err)
                        .color(egui::Color32::from_rgb(0xFF, 0x44, 0x44))
                        .size(13.0),
                );
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    actions.push(Action::HideSignIn);
                }
            });
        });
    // Window close and Escape can fire in the same frame: push at most one.
    if !open || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        actions.push(Action::HideSignIn);
    }
}

/// "Listen again" (history) + "Your playlists" shelves, drawn BEFORE Top songs
/// when the home feed has nothing to show.
pub fn draw_home_library_shelves(ui: &mut egui::Ui, app: &App, actions: &mut Vec<Action>) {
    let Some(lib) = &app.library else { return };
    if lib.history.is_empty() && lib.playlists.is_empty() {
        return;
    }
    if !lib.history.is_empty() {
        ui.label(
            egui::RichText::new("Listen again")
                .color(COLOR_TEXT_PRIMARY)
                .strong()
                .size(24.0),
        );
        ui.add_space(12.0);
        let current_id = app.queue.current().map(|t| t.id.as_str());
        egui::ScrollArea::horizontal()
            .id_salt("home_listen_again")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (idx, track) in lib.history.iter().take(20).enumerate() {
                        if super::draw_track_card(ui, track, current_id, actions) {
                            actions.push(Action::PlayList {
                                tracks: lib.history.clone(),
                                start: idx,
                                shuffle: None,
                            });
                        }
                        ui.add_space(16.0);
                    }
                });
            });
        ui.add_space(16.0);
    }
    if !lib.playlists.is_empty() {
        super::draw_shelf(ui, "Your playlists", &lib.playlists, "home_your_playlists", actions);
    }
}

pub fn draw_library_page(ui: &mut egui::Ui, app: &App, actions: &mut Vec<Action>) {
    if !app.signed_in {
        ui.vertical_centered(|ui| {
            ui.add_space(140.0);
            ui.add(Icon::Library.image(COLOR_TEXT_SECONDARY, 48.0));
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new("Sign in to see your library")
                    .color(COLOR_TEXT_SECONDARY)
                    .size(18.0),
            );
            ui.add_space(16.0);
            if ui.button("Sign in").clicked() {
                actions.push(Action::ShowSignIn);
            }
        });
        return;
    }
    if app.library_loading {
        ui.vertical_centered(|ui| {
            ui.add_space(100.0);
            ui.spinner();
            ui.add_space(12.0);
            ui.label(egui::RichText::new("Loading library…").color(COLOR_TEXT_SECONDARY));
        });
        return;
    }
    if let Some(err) = &app.library_error {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.label(
                egui::RichText::new(format!("Error loading library: {err}"))
                    .color(egui::Color32::from_rgb(0xFF, 0x44, 0x44))
                    .size(16.0),
            );
            ui.add_space(12.0);
            if ui.button("Retry").clicked() {
                actions.push(Action::Retry(super::View::Library));
            }
        });
        return;
    }
    let Some(lib) = &app.library else {
        return;
    };
    ui.horizontal(|ui| {
        ui.add(Icon::Library.image(COLOR_TEXT_SECONDARY, 24.0));
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Library")
                .color(COLOR_TEXT_PRIMARY)
                .strong()
                .size(24.0),
        );
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        selected_chip(ui, "Playlists", app.library_chip == LibraryChip::Playlists, actions, LibraryChip::Playlists);
        selected_chip(ui, "Songs", app.library_chip == LibraryChip::Songs, actions, LibraryChip::Songs);
        selected_chip(ui, "Albums", app.library_chip == LibraryChip::Albums, actions, LibraryChip::Albums);
        selected_chip(ui, "Artists", app.library_chip == LibraryChip::Artists, actions, LibraryChip::Artists);
    });
    ui.add_space(16.0);
    match app.library_chip {
        LibraryChip::Playlists => {
            card_grid(ui, &lib.playlists, actions);
        }
        LibraryChip::Albums => {
            card_grid(ui, &lib.albums, actions);
        }
        LibraryChip::Artists => {
            card_grid(ui, &lib.artists, actions);
        }
        LibraryChip::Songs => {
            // ponytail: grid/list toggle; grid only for now (list = liked tracks).
            let current_id = app.queue.current().map(|t| t.id.as_str());
            for (idx, track) in lib.liked.iter().enumerate() {
                super::draw_track_row(
                    ui,
                    idx,
                    track,
                    &lib.liked,
                    current_id,
                    super::TrackRowConfig::PLAYLIST,
                    actions,
                );
            }
        }
    }
    ui.add_space(40.0);
}
