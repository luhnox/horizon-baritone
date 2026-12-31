fn baritone_lines(game: &crate::game::Game<'_>, mut gizmos: Gizmos) -> Gizmos {
    crate::game::baritone::append_lines(game, &mut gizmos);
    gizmos
}
