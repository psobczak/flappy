use bevy::prelude::*;

use crate::game::GameState;

const GRAVITY: f32 = -500.0;
const JUMP_FORCE: f32 = 250.0;

pub fn plugin(app: &mut App) {
    app.register_type::<Player>();
    app.add_systems(OnEnter(GameState::InGame), spawn_player);
    app.add_systems(
        Update,
        (handle_input, apply_gravity).run_if(in_state(GameState::InGame)),
    );
}

pub const PLAYER_SIZE: Vec2 = Vec2::new(54.0, 20.0);

#[derive(Component, Reflect)]
pub struct Player {
    velocity: f32,
}

#[derive(Event)]
pub struct PlayerJumpedEvent;

#[derive(Resource)]
struct PlayerAssets(Handle<Image>);

fn spawn_player(mut commands: Commands, window: Single<&Window>, server: Res<AssetServer>) {
    let texture_handle = server.load("player.png");
    commands.spawn((
        Player { velocity: 0.0 },
        Transform::from_xyz(-window.width() / 2.0 + 64.0, 0.0, 10.0),
        Sprite {
            // custom_size: Some(PLAYER_SIZE),
            image: texture_handle,
            ..Default::default()
        },
        DespawnOnExit(GameState::GameOver),
    ));
}

fn apply_gravity(player: Single<(&mut Transform, &mut Player)>, time: Res<Time>) {
    let (mut transform, mut player) = player.into_inner();
    player.velocity += GRAVITY * time.delta_secs();
    transform.translation.y += player.velocity * time.delta_secs();
    if transform.translation.y < -250.0 {
        transform.translation.y = -250.0;
        player.velocity = 0.0;
    }
}

fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    player: Single<&mut Player>,
    mut commands: Commands,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        let mut player = player.into_inner();
        player.velocity = JUMP_FORCE;
        commands.trigger(PlayerJumpedEvent);
    }
}
