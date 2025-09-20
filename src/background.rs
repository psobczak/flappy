use bevy::prelude::*;

use crate::game::GameState;

const BACKGROUND_SPEED: f32 = 20.0;
const BACKGROUND_WIDTH: f32 = 400.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, (load_background_assets, spawn_background).chain());
    app.add_systems(
        Update,
        (move_background_camera, parallax_movement).run_if(in_state(GameState::InGame)),
    );
}

#[derive(Resource, Default)]
struct BackgroundAssets {
    background: Handle<Image>,
    clouds: Handle<Image>,
}

#[derive(Resource, Deref, DerefMut)]
struct BackgroundCamera(f32);

fn load_background_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let background = asset_server.load("background.png");
    let clouds = asset_server.load("clouds.png");

    commands.insert_resource(BackgroundAssets { background, clouds });
}

#[derive(Component)]
struct Background {
    width: f32,
    index: isize,
}

fn spawn_background(mut commands: Commands, background_assets: Res<BackgroundAssets>) {
    for i in -1..=1 {
        commands.spawn(far_background(
            i as f32 * BACKGROUND_WIDTH,
            background_assets.background.clone(),
            i,
        ));

        commands.spawn(middle_background(
            i as f32 * BACKGROUND_WIDTH,
            background_assets.clouds.clone(),
            i,
        ));
    }

    commands.insert_resource(BackgroundCamera(1.0));
}

fn background_element(
    x: f32,
    handle: Handle<Image>,
    layer: ParallaxLayer,
    index: isize,
) -> impl Bundle {
    (
        Background {
            width: BACKGROUND_WIDTH,
            index,
        },
        Transform::from_xyz(x, 0.0, layer.z_index()),
        Sprite {
            image: handle,
            ..Default::default()
        },
        layer,
    )
}

fn move_background_camera(mut camera: ResMut<BackgroundCamera>, time: Res<Time>) {
    camera.0 += BACKGROUND_SPEED * time.delta_secs();
}

fn parallax_movement(
    camera: Res<BackgroundCamera>,
    mut background_elements: Query<(&mut Transform, &ParallaxLayer, &Background)>,
) {
    for (mut transform, layer, background) in &mut background_elements {
        let parallax_offset = camera.0 * layer.factor();

        let mut wrapped = parallax_offset % background.width;
        if wrapped < 0.0 {
            wrapped += background.width;
        }

        transform.translation.x = background.index as f32 * background.width + wrapped;
    }
}

fn far_background(x: f32, handle: Handle<Image>, index: isize) -> impl Bundle {
    background_element(x, handle, ParallaxLayer::Far, index)
}

fn middle_background(x: f32, handle: Handle<Image>, index: isize) -> impl Bundle {
    background_element(x, handle, ParallaxLayer::Middle, index)
}

#[derive(Component)]
enum ParallaxLayer {
    Far,
    Middle,
    Near,
}

impl ParallaxLayer {
    fn factor(&self) -> f32 {
        match self {
            ParallaxLayer::Far => 0.3,
            ParallaxLayer::Middle => 0.5,
            ParallaxLayer::Near => 1.0,
        }
    }

    fn z_index(&self) -> f32 {
        match self {
            ParallaxLayer::Far => 0.0,
            ParallaxLayer::Middle => 1.0,
            ParallaxLayer::Near => 2.0,
        }
    }
}
