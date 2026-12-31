# Baritone for Horizon

A Rust port of [Baritone](https://github.com/cabaletta/baritone) (1.21.4) for
[Horizon](https://github.com/horizon-rust/horizon), the Rust rewrite of Minecraft Java Edition 26.4.1. It
is a Horizon **native mod**: a bundle of Rust source that `horizon-mixins` splices into the game before
it is compiled. The Java mod cannot run in Horizon, so this is written again against Horizon's own
world, collision and input code.

> **Status: close to complete.** [PARITY.md](PARITY.md) lists every class of Baritone 1.21.4 and says which are
> written from the Java, which are simpler, and which are missing. Every setting, command, process and behavior
> is here, `logAsToast` and the beacon beam of `renderGoalXZBeacon` included (the game's own toast and beam; with
> `renderGoalIgnoreDepth` the beam is scaled toward the camera so it shows through terrain). What is not done: the cached
> chunks drawn semitransparent (`renderCachedChunks`), because Horizon gives a mod no renderer of its own.
>
> One deliberate difference from the Java: `#mine` and `#goto <block>` of a block that is not found underground (logs, sand,
> flowers, crops, dirt) walk the surface looking for it instead of digging down to the strip-mining height, which is where the Java goes
> whatever the block is. Ores, ancient debris, the deepslate layer and the like still branch underground as in the Java.

This port targets Horizon Nightly `nightly-2026-12-30-66610a2`. The manifest pins
both Horizon and horizon-mixins because the native hooks use game internals.

## Using it

Commands are typed in chat with Baritone's prefix, `#`, and never reach the server. `#help` lists them
(click a line for its help), `#baritone` is `#set modified`, `#set list` lists the settings, and TAB
completes commands, settings, block names and properties, files, players and waypoints. Baritone keeps going with the chat or a menu
open. It works on multiplayer servers as the Java does, and most servers ban automation: that choice is yours.

The settings you changed are kept in `horizon-mods/.horizon-mod-data/baritone/settings.txt`, one `name value`
per line as in the Java's `baritone/settings.txt`. Edit it by hand and `#set load` reads it back.

The command names, aliases, descriptions and messages are Baritone 1.21.4's (`baritone.command.defaults`).

## Install

Enable the `.hmod` in the launcher's Native Mods screen and build it with the pinned
Nightly. To compile this checkout directly, run the following from its root:

```sh
horizon-launcher native-build . --version nightly-2026-12-30-66610a2 --trust-native-code
```

The launcher compiles the mixins and selects the resulting build. For packaging,
`cargo horizon-mod build` writes `target/horizon-mod/baritone.hmod`. On this SDK,
the packager then reports that it cannot compile game-modifying mixins directly.
Use `cargo horizon-mod check target/horizon-mod/baritone.hmod` to validate the
archive and the launcher to compile the native code.

### Signing key

The versions in the Horizon registry (horizon-rust/horizon-mods) are signed with a [minisign](https://jedisct1.github.io/minisign/) key
of the author of this port (luhnox). Since 2026-11-05 the key is

```
RWTHPH49xk0RxlR1W1RZwYeuLJjnGPW0U/nElRyWuiDh6S1zz9ey1QTj
```

(`minisign -Vm <file> -P <the key>` checks a file). It replaces the key of 1.1.38, whose secret half was lost; the
registry entry is changed by a pull request opened from the GitHub account `luhnox`, the owner the entry names, and this paragraph,
committed to the repository the entry names as its source, is the second place the new key is recorded.

## Layout

```
horizon-mod.toml        native mod metadata, SDK pins, modules and mixins
src/
  baritone.rs           Baritone and Core: the instance, the tick, the chat, the pathing control
  api/                  goals, settings, utils            (baritone.api.*)
  pathing/              A* search, move generation, costs, the path executor
  behavior/             pathing, look (free look), input, inventory   (baritone.behavior.*)
  process/              mine, follow, farm, explore, build, elytra, ...   (baritone.process.*)
  command/              the commands and their argument parser   (baritone.command.*)
  cache/  selection/  schematic/                          (baritone.cache, .selection, .utils.schematic)
  game/                 what touches the game: the world view, drawing, the bridge into its modules
  lib.rs, tests.rs      a crate of the parts that use no game types, so `cargo test` works on its own
  mixins/               one helper per game hook
PARITY.md               the class-by-class comparison with Baritone 1.21.4
```

`#[allow(dead_code)]` marks what the Java's API has and nothing in this mod calls, kept so that the API stays whole.

The manifest lists the game modules and points to the helper for each mixin.
`src/lib.rs` also assembles the game-independent modules for Cargo.

## Working on it

Run `cargo horizon-mod check` to resolve the pinned SDK, then `cargo test` for the
game-independent code. Use `horizon-launcher native-build` to compile the game hooks.

Rules of this code, learned the hard way on Horizon:

- A hook function holds one function and nothing else; keep it short and put the work in `src/`.
- A panic ends the whole game, so fallible calls return `Result` and the commands answer with a
  message instead of crashing.
- The instance is taken out of its cell for the length of a call (`baritone::with`); never keep a
  borrow of it across a call back into the game.
- Blocks are `Pos = [i32; 3]`; the player's own position is `[f64; 3]`.

## License

Baritone is LGPL-3.0 (with an anime exception, see its [LICENSE-Part-2.jpg](LICENSE-Part-2.jpg)) and this is a derivative of it,
so it is LGPL-3.0 as well: [LICENSE](LICENSE), [COPYING](COPYING) and [NOTICE.md](NOTICE.md).
