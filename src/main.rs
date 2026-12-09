mod assets;
mod game;
mod render;
mod storage;
mod types;

use crate::{
    assets::load_assets,
    render::*,
    storage::read_records,
    types::{Dir, Game, Screen},
};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Pac-Man".into(),
        window_width: 720,
        window_height: 850,
        window_resizable: true,
        high_dpi: false,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    let assets = load_assets().await;
    let mut game = Game::new();
    loop {
        let dt = get_frame_time().min(0.05);
        if is_key_pressed(KeyCode::M) {
            game.sound_muted = !game.sound_muted;
            if game.sound_muted {
                game.stop_siren(&assets);
            } else if game.mode == Screen::Playing {
                game.start_siren(&assets);
            }
        }
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape) {
            match game.mode {
                Screen::Playing => {
                    game.mode = Screen::Paused;
                    game.stop_siren(&assets);
                }
                Screen::Paused => {
                    game.mode = Screen::Playing;
                    game.start_siren(&assets);
                }
                _ => {}
            }
        }
        match game.mode {
            Screen::Title => {
                if is_key_pressed(KeyCode::L) {
                    game.records = read_records();
                    game.mode = Screen::Records;
                } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    game.selected_mode = game.selected_mode.next(-1);
                } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    game.selected_mode = game.selected_mode.next(1);
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    game.start(&assets);
                }
            }
            Screen::Records => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::L)
                {
                    game.mode = Screen::Title;
                }
            }
            Screen::Playing => {
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    game.wanted = Dir::Up;
                }
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                    game.wanted = Dir::Left;
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    game.wanted = Dir::Down;
                }
                if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    game.wanted = Dir::Right;
                }
                game.tick(dt, &assets);
            }
            Screen::Ready => {
                game.tick(dt, &assets);
            }
            Screen::Paused => {}
            Screen::GameOver => {
                if is_key_pressed(KeyCode::L) {
                    game.records = read_records();
                    game.mode = Screen::Records;
                } else if is_key_pressed(KeyCode::Enter) {
                    game.mode = Screen::Title;
                }
            }
        }
        clear_background(BLACK);
        match game.mode {
            Screen::Title => draw_title(&game, &assets),
            Screen::Records => draw_records(&game),
            Screen::Ready | Screen::Playing => draw_game(&game, &assets),
            Screen::Paused => {
                draw_game(&game, &assets);
                draw_overlay();
                draw_sprite_center(
                    &assets.paused,
                    screen_width() / 2.,
                    screen_height() / 2.,
                    1.4,
                );
            }
            Screen::GameOver => draw_game_over(&game, &assets),
        }
        next_frame().await;
    }
}
