use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.register_type::<Player>();
    app.add_systems(Startup, spawn_player);
}

#[derive(Component, Reflect)]
pub struct Player;

fn spawn_player(mut commands: Commands, window: Single<&Window>) {
    commands.spawn((
        Player,
        Transform::from_xyz(-window.width() / 2.0 + 64.0, 0.0, 10.0),
        Sprite {
            custom_size: Some(Vec2::splat(34.0)),
            ..Default::default()
        },
    ));
}
