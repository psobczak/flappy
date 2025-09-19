use bevy::prelude::*;

use crate::score::{Score, Scored};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_ui);
    app.add_systems(Update, update_score_text.run_if(resource_changed::<Score>));
}

#[derive(Component)]
struct ScoreText;

fn spawn_ui(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(5.0),
            ..Default::default()
        })
        .with_children(|parent| {
            parent.spawn((Text("0".into()), ScoreText));
        });
}

fn update_score_text(query: Single<&mut Text, With<ScoreText>>, score: Res<Score>) {
    let mut text = query.into_inner();
    text.0 = score.score.to_string();
}
