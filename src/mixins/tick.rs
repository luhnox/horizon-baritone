// Advance pathing on the window's tick, before the player and its inputs are simulated.
fn baritone_tick(game: &mut crate::game::Game<'_>) {
    if game.on(crate::game::baritone::ID) {
        crate::game::baritone::tick(game);
    } else {
        crate::game::baritone::stop_if_running(game);
    }
}
