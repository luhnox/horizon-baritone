fn baritone_click_mouse(
    game: &mut crate::game::Game<'_>,
    button: winit::event::MouseButton,
    pressed: bool,
) -> std::ops::ControlFlow<Result<()>> {
    if crate::game::baritone::click_mouse(game, button, pressed) {
        return std::ops::ControlFlow::Break(Ok(()));
    }
    std::ops::ControlFlow::Continue(())
}
