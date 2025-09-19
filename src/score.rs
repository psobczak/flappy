use bevy::prelude::*;

use crate::{pipe::Pipe, player::Player};

pub fn plugin(app: &mut App) {
    app.insert_resource(Score::default());
    app.add_systems(Update, detect_scroing_position);
    app.add_observer(on_pipe_spawned);
}

#[derive(Resource, Default)]
pub struct Score {
    pub score: u32,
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

fn on_pipe_spawned(trigger: Trigger<OnAdd, Pipe>, mut commands: Commands) {
    commands.entity(trigger.target()).observe(on_pipe_scored);
}

pub fn on_pipe_scored(_: Trigger<OnAdd, Scored>, mut stats: ResMut<Score>) {
    stats.score += 1;
    info!("Score: {}", stats.score);
}
