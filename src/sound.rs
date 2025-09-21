use bevy::{
    audio::{PlaybackMode, Volume},
    prelude::*,
};

use crate::{
    game::{GameOverEvent, GameState},
    player::PlayerJumpedEvent,
    score::Scored,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, (load_audio_assets, spawn_background_music).chain());

    app.add_systems(
        Update,
        control_music_volume.run_if(in_state(GameState::InGame)),
    );

    app.add_observer(on_player_score);
    app.add_observer(on_player_jumped);
    app.add_observer(on_game_over);
}

#[derive(Resource)]
struct AudioAssets {
    jump: Handle<AudioSource>,
    score: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    theme: Handle<AudioSource>,
}

fn load_audio_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let jump = asset_server.load("sounds/jump.ogg");
    let score = asset_server.load("sounds/score.ogg");
    let hit = asset_server.load("sounds/hit.ogg");
    let theme = asset_server.load("sounds/theme.ogg");

    commands.insert_resource(AudioAssets {
        jump,
        score,
        hit,
        theme,
    });
}

#[derive(Component)]
struct SFX;

#[derive(Component)]
struct Music;

fn on_player_score(_: On<Add, Scored>, assets: Res<AudioAssets>, mut commands: Commands) {
    let sound = assets.score.clone();
    commands.spawn(sound_effect(sound));
}

fn on_player_jumped(_: On<PlayerJumpedEvent>, assets: Res<AudioAssets>, mut commands: Commands) {
    let sound = assets.jump.clone();
    commands.spawn(sound_effect(sound));
}

fn on_game_over(_: On<GameOverEvent>, assets: Res<AudioAssets>, mut commands: Commands) {
    let sound = assets.hit.clone();
    commands.spawn(sound_effect(sound));
}

fn spawn_background_music(assets: Res<AudioAssets>, mut commands: Commands) {
    let music = assets.theme.clone();
    commands.spawn(looping_music(music));
}

fn sound_effect(handle: Handle<AudioSource>) -> impl Bundle {
    (
        SFX,
        AudioPlayer::new(handle),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            ..Default::default()
        },
    )
}

fn looping_music(handle: Handle<AudioSource>) -> impl Bundle {
    (
        Music,
        AudioPlayer::new(handle),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::Linear(0.3),
            ..Default::default()
        },
    )
}

fn control_music_volume(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut music: Query<&mut AudioSink, With<Music>>,
) {
    if keyboard.just_pressed(KeyCode::KeyM) {
        info!("Toggling music mute");
        for mut sink in music.iter_mut() {
            if !sink.is_muted() {
                sink.mute();
                return;
            }

            sink.unmute();
        }
    }
}
