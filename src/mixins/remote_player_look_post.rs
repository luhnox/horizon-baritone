fn baritone_remote_player_look_post(result: Result<()>, game: &mut crate::game::Game<'_>) -> Result<()> {
    // Position and rotation have been sent; give the view back before the next frame.
    crate::game::baritone::look_post(game);
    result
}
