use std::time::Duration;

use bevy::{
    math::bounding::{Aabb2d, IntersectsVolume},
    prelude::*,
    time::common_conditions::on_timer,
};

use crate::{
    game::{GameOverEvent, GameState},
    player::{PLAYER_SIZE, Player},
    score::Scorable,
};

const PIPE_SIZE: Vec2 = Vec2::splat(64.0);
const MAX_SEGMENTS: u32 = 4;
const PIPE_Z_INDEX: f32 = 5.0;

pub fn plugin(app: &mut App) {
    app.register_type::<PipeAssets>();
    app.add_systems(Startup, load_pipe_assets);
    app.add_systems(
        Update,
        (
            move_pipes,
            detect_pipes_position,
            detect_collision,
            spawn_pipe.run_if(on_timer(Duration::from_secs(3))),
        )
            .run_if(in_state(GameState::InGame)),
    );

    app.add_observer(on_pipe_out_of_bounds);
}

#[derive(Component)]
pub struct Pipe;

#[derive(Component)]
pub struct PipeSegment;

#[derive(Component, Clone)]
pub enum PipeDirection {
    Up,
    Down,
}

fn load_pipe_assets(
    mut commands: Commands,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    asset_server: Res<AssetServer>,
) {
    let texture = asset_server.load("pipes.png");

    let layout =
        TextureAtlasLayout::from_grid(UVec2::splat(PIPE_SIZE.as_uvec2().x), 2, 1, None, None);

    let top_atlas = TextureAtlas {
        layout: layouts.add(layout.clone()),
        index: 0,
    };

    let segment_atlas = TextureAtlas {
        layout: layouts.add(layout),
        index: 1,
    };

    commands.insert_resource(PipeAssets {
        texture,
        top_atlas,
        segment_atlas,
    });
}

#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
struct PipeAssets {
    texture: Handle<Image>,
    top_atlas: TextureAtlas,
    segment_atlas: TextureAtlas,
}

fn spawn_pipe(mut commands: Commands, assets: Res<PipeAssets>, window: Single<&Window>) {
    let x = window.width() / 2.0 + PIPE_SIZE.x + 10.0;
    let top_segments = fastrand::u32(0..=MAX_SEGMENTS);
    let bottom_segments = MAX_SEGMENTS - top_segments;

    commands
        .spawn((top_pipe(x, top_segments, &assets, &window),))
        .with_children(|parent| {
            for i in 0..top_segments {
                parent.spawn((segment(
                    -PIPE_SIZE.y * i as f32,
                    &PipeDirection::Up,
                    &assets,
                ),));
            }
        });

    commands
        .spawn((bottom_pipe(x, bottom_segments, &assets, &window),))
        .with_children(|parent| {
            for i in 0..bottom_segments {
                parent.spawn((segment(
                    PIPE_SIZE.y * i as f32,
                    &PipeDirection::Down,
                    &assets,
                ),));
            }
        });
}

fn pipe(
    x: f32,
    direction: PipeDirection,
    segments: u32,
    assets: &PipeAssets,
    window: &Window,
) -> impl Bundle {
    let mut sprite = Sprite::from_atlas_image(assets.texture.clone(), assets.top_atlas.clone());
    match direction {
        PipeDirection::Up => sprite.flip_y = false,
        PipeDirection::Down => sprite.flip_y = true,
    }

    let y_position = match direction {
        PipeDirection::Up => {
            -window.height() / 2.0 + PIPE_SIZE.y / 2.0 + (segments as f32 * PIPE_SIZE.y)
        }
        PipeDirection::Down => {
            window.height() / 2.0 - PIPE_SIZE.y / 2.0 - (segments as f32 * PIPE_SIZE.y)
        }
    };

    (
        sprite,
        Transform::from_xyz(x, y_position, PIPE_Z_INDEX),
        DespawnOnExit(GameState::GameOver),
        Pipe,
    )
}

fn top_pipe(x: f32, segments: u32, assets: &PipeAssets, window: &Window) -> impl Bundle {
    (
        pipe(x, PipeDirection::Up, segments, assets, window),
        Scorable,
    )
}

fn bottom_pipe(x: f32, segments: u32, assets: &PipeAssets, window: &Window) -> impl Bundle {
    pipe(x, PipeDirection::Down, segments, assets, window)
}

fn segment(y_position: f32, direction: &PipeDirection, assets: &PipeAssets) -> impl Bundle {
    let offset = match direction {
        PipeDirection::Up => -PIPE_SIZE.y,
        PipeDirection::Down => PIPE_SIZE.y,
    };

    (
        Sprite::from_atlas_image(assets.texture.clone(), assets.segment_atlas.clone()),
        Transform::from_xyz(0.0, y_position + offset, PIPE_Z_INDEX),
        PipeSegment,
    )
}

fn move_pipes(mut query: Query<&mut Transform, With<Pipe>>, time: Res<Time>) {
    for mut transform in &mut query {
        transform.translation.x -= 100.0 * time.delta_secs();
    }
}

fn detect_pipes_position(
    pipes: Query<(Entity, &GlobalTransform), With<Pipe>>,
    window: Single<&Window>,
    mut commands: Commands,
) {
    let left_bound = -window.width() / 2.0 - PIPE_SIZE.x;

    for (entity, transform) in &pipes {
        if transform.translation().x < left_bound {
            commands.trigger(PipeToDespawn(entity));
        }
    }
}

fn on_pipe_out_of_bounds(trigger: On<PipeToDespawn>, mut commands: Commands) {
    commands.entity(trigger.event().0).try_despawn();
}

#[derive(EntityEvent)]
struct PipeToDespawn(Entity);

fn detect_collision(
    mut commands: Commands,
    pipes: Query<&GlobalTransform, Or<(With<Pipe>, With<PipeSegment>)>>,
    player: Single<&GlobalTransform, With<Player>>,
) {
    let player_transform = player.into_inner();
    let player_collider = Aabb2d::new(
        player_transform.translation().truncate(),
        (PLAYER_SIZE - 4.0) / 2.0,
    );

    for pipe_transform in &pipes {
        let pipes_collider = Aabb2d::new(pipe_transform.translation().truncate(), PIPE_SIZE / 2.0);

        if player_collider.intersects(&pipes_collider) {
            commands.trigger(GameOverEvent);
            return;
        }
    }
}
