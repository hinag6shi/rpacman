use crate::types::Assets;
use macroquad::{audio::*, prelude::*};

fn load_tex(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Nearest);
    texture
}
async fn load_snd(bytes: &[u8]) -> Sound {
    macroquad::audio::load_sound_from_bytes(bytes)
        .await
        .expect("audio asset could not be decoded")
}
pub(crate) async fn load_assets() -> Assets {
    Assets {
        maze: load_tex(include_bytes!("../assets/MAZE.png")),
        pacman: load_tex(include_bytes!("../assets/pacman/pacman-move.png")),
        ghosts: [
            load_tex(include_bytes!("../assets/ghosts/blinky.png")),
            load_tex(include_bytes!("../assets/ghosts/pinky.png")),
            load_tex(include_bytes!("../assets/ghosts/inky.png")),
            load_tex(include_bytes!("../assets/ghosts/clyde.png")),
        ],
        frightened: load_tex(include_bytes!("../assets/ghosts/frightened.png")),
        eyes: load_tex(include_bytes!("../assets/ghosts/eyes.png")),
        fruit: load_tex(include_bytes!("../assets/fruits/fruits.png")),
        life: load_tex(include_bytes!("../assets/pacman/pacman-lives.png")),
        paused: load_tex(include_bytes!("../assets/ui/paused.png")),
        siren: load_snd(include_bytes!("../assets/audio/siren.wav")).await,
        start_sfx: load_snd(include_bytes!("../assets/audio/game_start.wav")).await,
        eat_dot: load_snd(include_bytes!("../assets/audio/eat_dot.wav")).await,
        fright: load_snd(include_bytes!("../assets/audio/ghost_fright.wav")).await,
        eat_ghost: load_snd(include_bytes!("../assets/audio/eat_ghost.wav")).await,
        extra_life: load_snd(include_bytes!("../assets/audio/get_extra_life.wav")).await,
        death: load_snd(include_bytes!("../assets/audio/pacman_death.wav")).await,
        fruit_sfx: load_snd(include_bytes!("../assets/audio/eat_fruit.wav")).await,
        intermission: load_snd(include_bytes!("../assets/audio/intermission.wav")).await,
    }
}
