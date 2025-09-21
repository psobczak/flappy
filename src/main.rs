mod background;
mod game;
mod pipe;
mod player;
mod score;
mod sound;
mod ui;

use bevy::{prelude::*, window::WindowResolution};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Doggo".to_string(),
                    resizable: false,
                    resolution: WindowResolution::new(400, 500),
                    ..default()
                }),
                ..Default::default()
            })
            .set(ImagePlugin::default_nearest()),))
        .add_plugins((
            pipe::plugin,
            player::plugin,
            score::plugin,
            ui::plugin,
            game::plugin,
            background::plugin,
            sound::plugin,
        ))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
