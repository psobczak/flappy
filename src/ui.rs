use bevy::prelude::*;

use crate::{
    game::GameState,
    score::{NewGameScoreEvent, Score},
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_ui);
    app.add_systems(Update, update_score_text.run_if(resource_changed::<Score>));

    app.add_observer(on_new_best_score);
}

#[derive(Component)]
struct UiRoot;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct BestScoreText;

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            display: Display::Grid,
            width: percent(100),
            height: percent(100),
            grid_template_columns: vec![GridTrack::auto()],
            grid_template_rows: vec![GridTrack::auto(), GridTrack::auto()],
            ..Default::default()
        },
        UiRoot,
        children![ui_row(regular_score_text())],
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

fn text(s: impl Into<String>, c: impl Component, font_size: f32) -> impl Bundle {
    (
        Text(s.into()),
        TextFont {
            font_size,
            ..Default::default()
        },
        TextLayout::new_with_justify(Justify::Center),
        c,
    )
}

fn despawnable_on_exit_text(
    s: impl Into<String>,
    c: impl Component,
    font_size: f32,
) -> impl Bundle {
    (text(s, c, font_size), DespawnOnExit(GameState::GameOver))
}

fn new_best_score_text(score: &Score) -> impl Bundle {
    despawnable_on_exit_text(
        format!("NEW BEST SCORE: {}", score.best_score),
        BestScoreText,
        33.0,
    )
}

fn regular_score_text() -> impl Bundle {
    text("0", ScoreText, 32.0)
}

fn update_score_text(query: Single<&mut Text, With<ScoreText>>, score: Res<Score>) {
    let mut text = query.into_inner();
    text.0 = score.score.to_string();
}

fn on_new_best_score(
    _: On<NewGameScoreEvent>,
    mut commands: Commands,
    root: Single<Entity, With<UiRoot>>,
    score: Res<Score>,
) {
    commands
        .entity(*root)
        .with_child(new_best_score_text(&score));
}
