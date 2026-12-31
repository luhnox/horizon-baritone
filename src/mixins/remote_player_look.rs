fn baritone_remote_player_look(game: &mut crate::game::Game<'_>) {
    // The hand tick has already sampled the camera before this hidden motion aim.
    crate::game::baritone::look_pre(game);
}
