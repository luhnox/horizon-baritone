fn baritone_unload(game: &crate::game::Game<'_>, x: i32, z: i32) {
    if game.on(crate::game::baritone::ID)
        && game.native_window()
        && let Some(chunk) = game.world.chunks.get(&(x, z))
    {
        let world = crate::game::baritone_world_data::world_key(game);
        crate::game::baritone_unload::push(world, (x, z, chunk.clone()));
    }
}
