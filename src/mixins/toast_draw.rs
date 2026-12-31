fn baritone_toast_draw(game: &mut crate::game::Game<'_>, mut batch: HudBatch) -> HudBatch {
    if !game.ui.hide_gui {
        crate::game::baritone::draw_toast(game, &mut batch);
    }
    batch
}
