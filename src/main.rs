mod pipe;
mod player;
mod score;
mod ui;

use bevy::{prelude::*, window::WindowResolution};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Doggo".to_string(),
                resizable: false,
                resolution: WindowResolution::new(400, 500),
                ..default()
            }),
            ..Default::default()
        }),))
        .init_state::<GameState>()
        .add_sub_state::<IsPaused>()
        .add_plugins((pipe::plugin, player::plugin, score::plugin, ui::plugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameState {
    Menu,
    #[default]
    InGame,
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, SubStates)]
#[source(GameState = GameState::InGame)]
#[states(scoped_entities)]
pub enum IsPaused {
    #[default]
    Running,
    Paused,
}
