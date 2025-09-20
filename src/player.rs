use avian2d::prelude::{Collider, GravityScale, LinearVelocity, RigidBody};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.register_type::<Player>();
    app.add_systems(Startup, spawn_player);
    app.add_systems(Update, jump);
}

const PLAYER_SIZE: Vec2 = Vec2::splat(32.0);

#[derive(Component, Reflect)]
pub struct Player;

fn spawn_player(mut commands: Commands, window: Single<&Window>) {
    commands.spawn((
        Player,
        Transform::from_xyz(-window.width() / 2.0 + 64.0, 0.0, 10.0),
        Sprite {
            custom_size: Some(PLAYER_SIZE),
            ..Default::default()
        },
        Collider::rectangle(PLAYER_SIZE.x, PLAYER_SIZE.y),
        RigidBody::Dynamic,
        GravityScale(10.0),
    ));
}

fn jump(player: Single<&mut LinearVelocity, With<Player>>, keys: Res<ButtonInput<KeyCode>>) {
    let mut impulse = player.into_inner();
    if keys.just_pressed(KeyCode::Space) {
        impulse.0 = Vec2::Y * 100.0;
        info!("{:?}", impulse);
    }
}
