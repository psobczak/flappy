use std::time::Duration;

use avian2d::prelude::{Collider, RigidBody};
use bevy::{prelude::*, time::common_conditions::on_timer};

const PIPE_SIZE: Vec2 = Vec2::splat(64.0);
const MAX_SEGMENTS: u32 = 4;

pub fn plugin(app: &mut App) {
    app.register_type::<PipeAssets>();
    app.add_systems(Startup, load_pipe_assets);
    app.add_systems(
        Update,
        (
            move_pipes,
            detect_pipes_position,
            draw_pipe_gizmos,
            spawn_pipe.run_if(on_timer(Duration::from_secs(3))),
        ),
    );

    app.add_observer(on_pipe_out_of_bounds);
}

#[derive(Component)]
pub struct Pipe {
    top_segments: u32,
    bottom_segments: u32,
}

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
        .spawn((
            Transform::from_xyz(x, 0.0, 0.0),
            Visibility::Visible,
            Pipe {
                top_segments,
                bottom_segments,
            },
        ))
        .with_children(|parent| {
            parent
                .spawn(top_pipe(top_segments, &assets, &window))
                .with_children(|parent| {
                    for i in 0..top_segments {
                        parent.spawn(segment(
                            -PIPE_SIZE.y * i as f32,
                            &PipeDirection::Up,
                            &assets,
                        ));
                    }
                });
            parent
                .spawn(bottom_pipe(bottom_segments, &assets, &window))
                .with_children(|parent| {
                    for i in 0..bottom_segments {
                        parent.spawn(segment(
                            PIPE_SIZE.y * i as f32,
                            &PipeDirection::Down,
                            &assets,
                        ));
                    }
                });
        });
}

// fn on_pipe_spawned(
//     trigger: Trigger<OnAdd, Pipe>,
//     pipes: Query<(&Pipe, &GlobalTransform)>,
//     mut commands: Commands,
//     assets: Res<PipeAssets>,
//     window: Single<&Window>,
// ) {
//     let Ok((pipe, transform)) = pipes.get(trigger.target()) else {
//         error!("Failed to get pipe component for spawned pipe");
//         return;
//     };

//     let x_position = transform.translation().x;
//     commands.entity(trigger.target()).with_children(|parent| {
//         parent.spawn(top_pipe(x_position, pipe.top_segments, &assets, &window));
//         parent.spawn(bottom_pipe(
//             x_position,
//             pipe.bottom_segments,
//             &assets,
//             &window,
//         ));
//     });
// }

// fn on_pipe_spawned(
//     trigger: Trigger<OnAdd, Pipe>,
//     pipes: Query<(&Pipe, &GlobalTransform)>,
//     mut commands: Commands,
//     assets: Res<PipeAssets>,
// ) {
//     let Ok((pipe, transform)) = pipes.get(trigger.target()) else {
//         error!("Failed to get pipe component for spawned pipe");
//         return;
//     };

//     let mut current_y = transform.translation().y;

//     commands.entity(trigger.target()).with_children(|parent| {
//         for _ in 0..pipe.segments {
//             let segment = segment(current_y, &pipe.direction, &assets);
//             current_y += match pipe.direction {
//                 PipeDirection::Up => -PIPE_SIZE.y,
//                 PipeDirection::Down => PIPE_SIZE.y,
//             };

//             parent.spawn(segment);
//         }
//     });
// }

fn draw_pipe_gizmos(mut gizmos: Gizmos, pipes: Query<(&Pipe, &GlobalTransform)>) {
    for (_, transform) in &pipes {
        let x = transform.translation().x;
        gizmos.line_2d(Vec2::new(x, -300.0), Vec2::new(x, 300.0), Srgba::GREEN);
    }
}

fn pipe(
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
        Transform::from_xyz(0.0, y_position, 0.0),
        Collider::rectangle(PIPE_SIZE.x - 10.0, PIPE_SIZE.y),
        RigidBody::Static,
    )
}

fn top_pipe(segments: u32, assets: &PipeAssets, window: &Window) -> impl Bundle {
    pipe(PipeDirection::Up, segments, assets, window)
}

fn bottom_pipe(segments: u32, assets: &PipeAssets, window: &Window) -> impl Bundle {
    pipe(PipeDirection::Down, segments, assets, window)
}

fn segment(y_position: f32, direction: &PipeDirection, assets: &PipeAssets) -> impl Bundle {
    let offset = match direction {
        PipeDirection::Up => -PIPE_SIZE.y,
        PipeDirection::Down => PIPE_SIZE.y,
    };

    (
        Sprite::from_atlas_image(assets.texture.clone(), assets.segment_atlas.clone()),
        Transform::from_xyz(0.0, y_position + offset, 0.0),
        Collider::rectangle(PIPE_SIZE.x - 10.0, PIPE_SIZE.y),
        RigidBody::Static,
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

fn on_pipe_out_of_bounds(trigger: Trigger<PipeToDespawn>, mut commands: Commands) {
    commands.entity(trigger.event().0).try_despawn();
}

#[derive(Event)]
struct PipeToDespawn(Entity);
