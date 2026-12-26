use bevy::{audio::Volume, prelude::*};

use crate::{audio, physics};

pub fn play_collide_sfx(
    mut commands: Commands,
    sfx_query: Query<&audio::components::CollisionSFX>,
    mut collision_messages: MessageReader<physics::messages::CollisionMessage>,
) {
    for message in collision_messages.read() {
        for entity in [message.a, message.b] {
            let Ok(sfx) = sfx_query.get(entity) else {
                continue;
            };
            let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(sfx.volume));
            commands.spawn((AudioPlayer::new(sfx.handle.clone()), settings));
        }
    }
}
