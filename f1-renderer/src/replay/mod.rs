pub mod args;
pub mod constants;
pub mod data;
pub mod geometry;
pub mod modes;
pub mod rendering;
pub mod state;
pub mod systems;
pub mod ui;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;

use crate::replay::args::{parse_args, SessionType};
use crate::replay::constants::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::replay::data::{load_replay_input, ReplayInput};

pub fn run() {
    let args = parse_args();
    let data_path = args
        .resolved_data_path()
        .unwrap_or_else(|e| panic!("{}", e));

    let input = load_replay_input(&data_path, args.session_type)
        .unwrap_or_else(|e| panic!("Failed to load replay input: {e}"));

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "F1 3D Replay".into(),
            resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
            ..default()
        }),
        ..default()
    }))
    .add_plugins(EguiPlugin)
    .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.1)));

    match input {
        ReplayInput::Race(data) => {
            modes::race::configure(&mut app, data, args.track.as_deref());
        }
        ReplayInput::Qualifying(data) => {
            modes::qualifying::configure(&mut app, data, args.track.as_deref());
        }
    }

    if let Some(force_mode) = args.session_type {
        match force_mode {
            SessionType::Race => println!("Session mode: race"),
            SessionType::Qualifying => println!("Session mode: qualifying"),
        }
    }

    app.run();
}
