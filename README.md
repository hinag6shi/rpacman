# Pac-Man (Rust)

Native desktop port of [Couleslaw/Pac-man](https://github.com/Couleslaw/Pac-man), whose original is a Unity implementation of the classic arcade game.

## Run

```sh
cargo run --release
```

Assets are embedded into the executable, so the built game can be launched outside the project directory. The local high score is stored under `$XDG_DATA_HOME/rcii-pacman/` or `~/.local/share/rcii-pacman/`.

## Controls

- Arrow keys or WASD: move
- Space or Escape: pause / resume
- M: mute / unmute
- L: open personal records from the title or game over screen
- Enter: start or return to the title screen

## Port contents

The game is rendered with the original pixel-art maze and character sprites in a native desktop window. It uses the original 28×31 maze and sound effects, and implements the four ghost personalities, scatter/chase/frightened/dead modes, power pellets, tunnel wraparound, fruit bonuses, lives, pause, persistent high score, and a leaderboard of the 15 best local runs. The leaderboard is stored alongside the high score. The original game description and mechanics are documented in the linked repository README.

The copied graphics and sound assets are from the referenced project and the sources credited in its README. This Rust port is an independent implementation; it does not include Unity project files.
