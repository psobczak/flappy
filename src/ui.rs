use bevy::prelude::*;

use crate::{
    game::{GameOverEvent, GameState},
    score::{NewGameScoreEvent, Score},
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, (load_ui_assets, spawn_ui).chain());
    app.add_systems(Update, update_score_text.run_if(resource_changed::<Score>));

    app.add_observer(on_new_best_score);
    app.add_observer(on_game_over);
}

#[derive(Resource)]
struct UiAssets {
    font: Handle<Font>,
    restart: Handle<Image>,
}

fn load_ui_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("mago2.ttf");
    let restart = asset_server.load("restart.png");
    commands.insert_resource(UiAssets { font, restart });
}

#[derive(Component)]
struct UiRoot;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct BestScoreText;

#[derive(Component)]
struct GameOverText;

#[derive(Component)]
struct Restart;

fn spawn_ui(mut commands: Commands, ui_assets: Res<UiAssets>) {
    commands.spawn((
        Node {
            display: Display::Grid,
            width: percent(100),
            height: percent(100),
            grid_template_columns: vec![GridTrack::auto()],
            grid_template_rows: vec![
                GridTrack::auto(),
                GridTrack::auto(),
                GridTrack::auto(),
                GridTrack::auto(),
            ],
            ..Default::default()
        },
        UiRoot,
        children![ui_row(regular_score_text(ui_assets.font.clone()))],
    ));
}

fn ui_row(text: impl Bundle) -> impl Bundle {
    (
        Node {
            display: Display::Grid,
            padding: UiRect::all(Val::Px(10.0)),
            ..Default::default()
        },
        children![text],
    )
}

fn text(
    s: impl Into<String>,
    c: impl Component,
    font_size: f32,
    font: Handle<Font>,
) -> impl Bundle {
    (
        Text(s.into()),
        TextFont {
            font,
            font_size,
            ..Default::default()
        },
        TextLayout::new_with_justify(Justify::Center),
        c,
        TextShadow {
            offset: Vec2::splat(4.0),
            color: Color::BLACK,
        },
    )
}

fn despawnable_on_exit_text(
    s: impl Into<String>,
    c: impl Component,
    font_size: f32,
    font: Handle<Font>,
) -> impl Bundle {
    (
        text(s, c, font_size, font),
        DespawnOnExit(GameState::GameOver),
    )
}

fn new_best_score_text(score: &Score, font: Handle<Font>) -> impl Bundle {
    despawnable_on_exit_text(
        format!("NEW BEST SCORE: {}", score.best_score),
        BestScoreText,
        60.0,
        font,
    )
}

fn game_over_text(font: Handle<Font>) -> impl Bundle {
    despawnable_on_exit_text("GAME OVER!", GameOverText, 60.0, font)
}

fn restart_text(font: Handle<Font>) -> impl Bundle {
    despawnable_on_exit_text("Press R to Restart", Restart, 55.0, font)
}

fn regular_score_text(font: Handle<Font>) -> impl Bundle {
    (text("0", ScoreText, 80.0, font),)
}

fn update_score_text(query: Single<&mut Text, With<ScoreText>>, score: Res<Score>) {
    let mut text = query.into_inner();
    text.0 = score.score.to_string();
}

fn on_new_best_score(
    _: On<NewGameScoreEvent>,
    mut commands: Commands,
    root: Single<Entity, With<UiRoot>>,
    ui_assets: Res<UiAssets>,
    score: Res<Score>,
) {
    let score = commands
        .spawn(new_best_score_text(&score, ui_assets.font.clone()))
        .id();
    commands.entity(*root).insert_child(2, score);
}

fn on_game_over(
    _: On<GameOverEvent>,
    mut commands: Commands,
    root: Single<Entity, With<UiRoot>>,
    ui_assets: Res<UiAssets>,
) {
    let game_over = commands.spawn(game_over_text(ui_assets.font.clone())).id();
    let restart = commands.spawn(restart_text(ui_assets.font.clone())).id();
    commands.entity(*root).insert_child(1, game_over);
    commands.entity(*root).insert_child(2, restart);
}
