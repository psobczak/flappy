mod pipe;
mod player;
mod score;
mod ui;

use avian2d::{PhysicsPlugins, prelude::PhysicsDebugPlugin};
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Doggo".to_string(),
                    resizable: false,
                    resolution: (400., 500.).into(),
                    ..default()
                }),
                ..Default::default()
            }),
            PhysicsPlugins::default(),
            // PhysicsDebugPlugin::default(),
        ))
        .add_plugins((pipe::plugin, player::plugin, score::plugin, ui::plugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
