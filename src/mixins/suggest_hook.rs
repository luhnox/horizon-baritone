fn baritone_suggest(game: &mut crate::game::Game<'_>) {
    if !game.on(crate::game::baritone::ID) {
        return;
    }
    let Some(screen) = game.ui.chat_screen.as_mut() else {
        return;
    };
    if !crate::game::baritone_tab::handles(&screen.input.value) {
        return;
    }
    let Some((input, cursor)) = screen.take_chat_query() else {
        return;
    };
    let end = input.char_indices().nth(cursor).map_or(input.len(), |(i, _)| i);
    let partial = &input[..end];
    let Some((start, names)) = crate::game::baritone_tab::suggest(partial) else {
        return;
    };
    // Horizon replaces the last whole word. Keep the prefix when completing the first word.
    let word = partial.rsplit_once(|c: char| c.is_ascii_whitespace()).map_or(0, |(rest, _)| rest.len() + 1);
    let retained = partial.get(word..start).unwrap_or_default();
    let entries = names.into_iter().map(|name| format!("{retained}{name}")).collect();
    screen.add_chat_suggestions(&input, cursor, entries);
}
