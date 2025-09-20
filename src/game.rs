use bevy::prelude::*;

use crate::player::Player;

pub fn plugin(app: &mut App) {
    app.init_state::<GameState>().add_sub_state::<IsPaused>();

    app.add_systems(
        Update,
        player_hit_ground.run_if(in_state(GameState::InGame)),
    );
    app.add_systems(Update, restart_game.run_if(in_state(GameState::GameOver)));

    app.add_observer(on_game_over);
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameState {
    Menu,
    #[default]
    InGame,
    GameOver,
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, SubStates)]
#[source(GameState = GameState::InGame)]
#[states(scoped_entities)]
pub enum IsPaused {
    #[default]
    Running,
    Paused,
}

#[derive(Event)]
pub struct GameOverEvent;

fn player_hit_ground(
    player: Single<&GlobalTransform, With<Player>>,
    mut commands: Commands,
    window: Single<&Window>,
) {
    let player_y = player.translation().y;
    if player_y <= -window.height() / 2.0 {
        info!("Game Over!");
        commands.trigger(GameOverEvent);
    }
}

fn on_game_over(_: On<GameOverEvent>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::GameOver);
}

fn restart_game(mut next_state: ResMut<NextState<GameState>>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        next_state.set(GameState::InGame);
    }
}
