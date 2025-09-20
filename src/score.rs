use bevy::prelude::*;

use crate::{
    game::{GameOverEvent, GameState},
    pipe::Pipe,
    player::Player,
};

pub fn plugin(app: &mut App) {
    app.insert_resource(Score::default());

    app.add_systems(Update, detect_scroing_position);
    app.add_systems(OnEnter(GameState::InGame), clear_score);

    app.add_observer(on_pipe_spawned);
    app.add_observer(on_game_over);
}

#[derive(Resource, Default)]
pub struct Score {
    pub score: u32,
    pub best_score: u32,
}

#[derive(Component)]
pub struct Scored;

fn detect_scroing_position(
    player: Single<&GlobalTransform, With<Player>>,
    pipes: Query<(Entity, &GlobalTransform), With<Pipe>>,
    mut commands: Commands,
) {
    let player_x = player.translation().x;
    for (pipe_entity, pipe_transform) in pipes.iter() {
        let pipe_x = pipe_transform.translation().x;
        if player_x > pipe_x {
            commands.entity(pipe_entity).try_insert(Scored);
        }
    }
}

fn on_pipe_spawned(on: On<Add, Pipe>, mut commands: Commands) {
    commands.entity(on.entity).observe(on_pipe_scored);
}

fn on_pipe_scored(_: On<Add, Scored>, mut stats: ResMut<Score>) {
    stats.score += 1;
    info!("Score: {}", stats.score);
}

#[derive(Event)]
pub struct NewGameScoreEvent;

fn on_game_over(_: On<GameOverEvent>, mut commands: Commands, mut stats: ResMut<Score>) {
    if stats.score > stats.best_score {
        stats.best_score = stats.score;
        commands.trigger(NewGameScoreEvent);
        info!("New Best Score: {}", stats.best_score);
    }
}

fn clear_score(mut stats: ResMut<Score>) {
    stats.score = 0;
}
