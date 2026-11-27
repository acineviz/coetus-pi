use crate::{models::GameEntry, scanner, settings::{parse_resolution, enumerate_input_devices, COMMON_RESOLUTIONS, Settings, settings_path}};
use eframe::egui;
use std::{collections::HashMap, fs, path::PathBuf, process::Command};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Library,
    Settings,
}

pub struct CoetusApp {
    games: Vec<GameEntry>,
    settings: Settings,
    settings_path: PathBuf,
    screen: Screen,
    selected: usize,
    input_devices: Vec<String>,
    status: Option<String>,
    icons: HashMap<PathBuf, egui::TextureHandle>,
}

impl CoetusApp {
    pub fn new(settings: Settings) -> Self {
        let games_directory = settings.games_directory.clone();
        let games = scanner::scan_games(&games_directory).unwrap_or_else(|error| {
            eprintln!("Could not scan games directory: {error}");
            Vec::new()
        });
        Self {
            games,
            settings,
            settings_path: settings_path(),
            screen: Screen::Library,
            selected: 0,
            input_devices: enumerate_input_devices(),
            status: None,
            icons: HashMap::new(),
        }
    }

    fn save_settings(&mut self) {
        match self.settings.save(&self.settings_path) {
            Ok(_) => self.status = Some("Settings saved".to_string()),
            Err(error) => self.status = Some(format!("Could not save settings: {error}")),
        }
    }

    fn refresh_games(&mut self) {
        match scanner::scan_games(&self.settings.games_directory) {
            Ok(games) => {
                self.games = games;
                self.selected = self.selected.min(self.games.len().saturating_sub(1));
                self.status = Some("Game library refreshed".to_string());
            }
            Err(error) => self.status = Some(format!("Could not refresh library: {error}")),
        }
    }

    fn launch_game(&mut self, game: &GameEntry) {
        let result = if let Some(path) = game.launch_file() {
            if path.file_name().and_then(|n| n.to_str()) == Some("launch.sh") {
                Command::new("/bin/bash").arg(&path).current_dir(&game.folder).spawn()
            } else if path.file_name().and_then(|n| n.to_str()) == Some(".launch") {
                let command = fs::read_to_string(&path)
                    .unwrap_or_default()
                    .lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .map(str::to_string);
                match command {
                    Some(command) => Command::new("/bin/sh").arg("-c").arg(command).current_dir(&game.folder).spawn(),
                    None => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "launch command is empty")),
                }
            } else {
                Command::new(&path).current_dir(&game.folder).spawn()
            }
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "No launch.sh, .launch, or launch file found",
            ))
        };

        self.status = match result {
            Ok(_) => Some(format!("Launched {}", game.title)),
            Err(error) => Some(format!("Could not launch {}: {error}", game.title)),
        };
    }
}

impl eframe::App for CoetusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.screen == Screen::Settings {
            self.screen = Screen::Library;
        }

        egui::CentralPanel::default().show(ctx, |ui| match self.screen {
            Screen::Library => self.show_library(ui),
            Screen::Settings => self.show_settings(ui),
        });
    }
}

impl CoetusApp {
    fn show_library(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Coetus Pi");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh").clicked() { self.refresh_games(); }
                if ui.button("Settings").clicked() { self.screen = Screen::Settings; }
            });
        });
        ui.separator();

        if self.games.is_empty() {
            ui.add_space(30.0);
            ui.centered_and_justified(|ui| ui.label("No games found. Add folders inside the Games directory."));
            if let Some(status) = &self.status { ui.label(status); }
            return;
        }

        let left_right = ui.input(|i| i.key_pressed(egui::Key::ArrowRight));
        let left = ui.input(|i| i.key_pressed(egui::Key::ArrowLeft));
        let down = ui.input(|i| i.key_pressed(egui::Key::ArrowDown));
        let up = ui.input(|i| i.key_pressed(egui::Key::ArrowUp));
        if left_right { self.selected = (self.selected + 1).min(self.games.len() - 1); }
        if left { self.selected = self.selected.saturating_sub(1); }
        if down { self.selected = (self.selected + 3).min(self.games.len() - 1); }
        if up { self.selected = self.selected.saturating_sub(3); }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let game = self.games[self.selected].clone();
            self.launch_game(&game);
        }

        let available = ui.available_width();
        let columns = ((available / 210.0).floor() as usize).clamp(2, 6);
        egui::Grid::new("game_grid")
            .spacing([12.0, 12.0])
            .min_col_width((available - 12.0 * (columns as f32 - 1.0)) / columns as f32)
            .show(ui, |ui| {
                let mut index = 0;
                while index < self.games.len() {
                    for column in 0..columns {
                        if index >= self.games.len() { break; }
                        let is_selected = index == self.selected;
                        let game = self.games[index].clone();
                        let response = ui.vertical_centered(|ui| {
                            egui::Frame::canvas(ui.style()).show(ui, |ui| {
                                ui.set_min_size(egui::vec2(120.0, 120.0));
                                if let Some(icon) = &game.icon {
                                    if let Some(texture) = self.load_icon(ui.ctx(), icon) {
                                        ui.add_sized([112.0, 112.0], egui::Image::new(&texture).fit_to_original_size(1.0));
                                    } else {
                                        ui.centered_and_justified(|ui| ui.label("No icon"));
                                    }
                                } else {
                                    ui.centered_and_justified(|ui| ui.label("No icon"));
                                }
                            });
                            let button = egui::Button::new(&game.title).selected(is_selected);
                            if ui.add_sized([160.0, 36.0], button).clicked() {
                                self.selected = index;
                                self.launch_game(&game);
                            }
                        }).response;
                        if response.clicked() { self.selected = index; }
                        if is_selected { response.request_focus(); }
                        index += 1;
                        if column + 1 < columns { ui.end_row(); }
                    }
                    ui.end_row();
                }
            });

        if let Some(status) = &self.status { ui.add_space(8.0); ui.label(status); }
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Settings");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Back").clicked() { self.screen = Screen::Library; }
            });
        });
        ui.separator();

        ui.group(|ui| {
            ui.heading("Game Library");
            let mut games_directory = self.settings.games_directory.to_string_lossy().to_string();
            ui.horizontal(|ui| {
                ui.label("Games directory:");
                if ui.text_edit_singleline(&mut games_directory).changed() {
                    self.settings.games_directory = PathBuf::from(games_directory);
                }
            });
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.heading("Input Device");
            let mut selected = self.settings.input_device.clone().unwrap_or_else(|| "(none)".to_string());
            egui::ComboBox::from_id_salt("input_device")
                .selected_text(&selected)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(selected == "(none)", "(none)").clicked() {
                        selected = "(none)".to_string();
                    }
                    for device in &self.input_devices {
                        if ui.selectable_label(selected == *device, device).clicked() {
                            selected = device.clone();
                        }
                    }
                });
            self.settings.input_device = if selected == "(none)" { None } else { Some(selected) };
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.heading("Screen Resolution");
            egui::ComboBox::from_id_salt("resolution")
                .selected_text(&self.settings.resolution)
                .show_ui(ui, |ui| {
                    for resolution in COMMON_RESOLUTIONS {
                        ui.selectable_value(&mut self.settings.resolution, resolution.to_string(), *resolution);
                    }
                });
        });

        ui.add_space(12.0);
        if ui.button("Apply and Save").clicked() {
            if let Some((width, height)) = parse_resolution(&self.settings.resolution) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(width, height)));
            }
            self.save_settings();
            self.refresh_games();
        }

        if let Some(status) = &self.status { ui.add_space(8.0); ui.label(status); }
    }

    fn load_icon(&mut self, ctx: &egui::Context, path: &PathBuf) -> Option<egui::TextureHandle> {
        if let Some(texture) = self.icons.get(path) { return Some(texture.clone()); }
        let bytes = fs::read(path).ok()?;
        let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        let color_image = egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
        let texture = ctx.load_texture(path.to_string_lossy(), color_image, egui::TextureOptions::LINEAR);
        self.icons.insert(path.clone(), texture.clone());
        Some(texture)
    }
}
