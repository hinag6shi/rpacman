use crate::types::*;
use macroquad::prelude::*;

fn board_rect() -> Rect {
    let unit = ((screen_width() - 36.) / MAP_W as f32)
        .min((screen_height() - 126.) / MAP_H as f32)
        .min(24.);
    let width = MAP_W as f32 * unit;
    let height = MAP_H as f32 * unit;
    Rect::new(
        (screen_width() - width) / 2.,
        (screen_height() - height) / 2. + 8.,
        width,
        height,
    )
}

pub(crate) fn draw_title(g: &Game, _assets: &Assets) {
    clear_background(BLACK);
    let r = board_rect();
    draw_center("PAC-MAN", r.y + r.h * 0.27, 48., YELLOW);
    draw_center("ARROWS / WASD TO MOVE", r.y + r.h * 0.42, 21., WHITE);
    draw_center("SPACE / ESC TO PAUSE", r.y + r.h * 0.49, 18., GRAY);
    draw_center("M TO TOGGLE SOUND", r.y + r.h * 0.55, 18., GRAY);
    draw_center(
        &format!("<  {}  >", g.selected_mode.label()),
        r.y + r.h * 0.65,
        22.,
        YELLOW,
    );
    draw_center("UP / DOWN: SELECT MODE", r.y + r.h * 0.70, 15., GRAY);
    let mode_hint = match g.selected_mode {
        PlayMode::Classic => "CLEAR THE MAZE",
        PlayMode::TimeAttack => "SCORE AS MUCH AS YOU CAN IN 2 MINUTES",
        PlayMode::GhostHunt => "POWER PELLET: ALL GHOSTS, 2X POINTS",
    };
    draw_center(mode_hint, r.y + r.h * 0.74, 14., GRAY);
    draw_center("ENTER: START", r.y + r.h * 0.79, 22., WHITE);
    draw_center("L: PERSONAL RECORDS", r.y + r.h * 0.84, 16., SKYBLUE);
    draw_center(
        &format!("HIGH SCORE  {:06}", g.high_score),
        r.y + r.h * 0.89,
        18.,
        WHITE,
    );
    draw_center(
        "BLINKY     PINKY     INKY     CLYDE",
        r.y + r.h * 0.94,
        14.,
        SKYBLUE,
    );
}

pub(crate) fn draw_records(g: &Game) {
    clear_background(BLACK);
    let r = board_rect();
    draw_center("PERSONAL RECORDS", r.y + r.h * 0.16, 34., YELLOW);
    draw_center("BEST 15 RUNS", r.y + r.h * 0.23, 16., SKYBLUE);
    let row_height = (r.h * 0.48 / MAX_RECORDS as f32).clamp(18., 27.);
    let start_y = r.y + r.h * 0.31;
    if g.records.is_empty() {
        draw_center(
            "NO RECORDS YET — START A GAME!",
            start_y + row_height,
            18.,
            GRAY,
        );
    }
    for (index, record) in g.records.iter().enumerate() {
        let y = start_y + index as f32 * row_height;
        let color = if index == 0 { YELLOW } else { WHITE };
        let rank = format!("{:>2}.", index + 1);
        draw_text(&rank, r.x + r.w * 0.18, y, 18., color);
        draw_text(
            &format!("{:06}", record.score),
            r.x + r.w * 0.35,
            y,
            18.,
            color,
        );
        draw_text(
            &format!("LEVEL {:02}", record.level),
            r.x + r.w * 0.59,
            y,
            18.,
            color,
        );
    }
    draw_center("ENTER / ESC / L: BACK", r.y + r.h * 0.86, 18., GRAY);
}

pub(crate) fn draw_game(g: &Game, a: &Assets) {
    let r = board_rect();
    let unit = r.w / MAP_W as f32;
    draw_texture_ex(
        &a.maze,
        r.x,
        r.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(r.w, r.h)),
            source: Some(Rect::new(228., 0., 224., 248.)),
            ..Default::default()
        },
    );
    for row in 0..MAP_H {
        for col in 0..MAP_W {
            if g.eaten[row][col] {
                continue;
            }
            let x = r.x + (col as f32 + 0.5) * unit;
            let y = r.y + (row as f32 + 0.5) * unit;
            match g.map[row][col] {
                '.' | 'B' => draw_circle(
                    x,
                    y,
                    (unit * 0.075).max(1.0),
                    Color::from_rgba(255, 184, 151, 255),
                ),
                'o' => {
                    let pulse = 1. + (get_time() * 6.).sin() as f32 * 0.12;
                    draw_circle(
                        x,
                        y,
                        unit * 0.22 * pulse,
                        Color::from_rgba(255, 185, 151, 255),
                    );
                }
                _ => {}
            }
        }
    }
    if let Some(fruit) = g.fruit_kind {
        let x = r.x + 14.5 * unit;
        let y = r.y + (MAP_H as f32 - 13.5) * unit;
        draw_part(
            &a.fruit,
            x - unit * 0.45,
            y - unit * 0.45,
            unit * 0.9,
            unit * 0.9,
            Rect::new((fruit % 8) as f32 * 14., 0., 14., 14.),
        );
    }
    for ghost in &g.ghosts {
        draw_ghost(ghost, a, r, unit, g.fright_clock);
    }
    draw_pacman(g, a, r, unit);

    let header_y = r.y - 17.;
    draw_text(&format!("{:06}", g.score), r.x, header_y, 20., WHITE);
    match g.play_mode {
        PlayMode::Classic => draw_center(
            &format!("HIGH SCORE  {:06}", g.high_score),
            r.y - 22.,
            16.,
            YELLOW,
        ),
        PlayMode::TimeAttack => {
            let seconds = g.time_left.ceil() as u32;
            draw_center(
                &format!("TIME  {:02}:{:02}", seconds / 60, seconds % 60),
                r.y - 22.,
                16.,
                YELLOW,
            );
        }
        PlayMode::GhostHunt => draw_center("GHOST HUNT", r.y - 22., 16., PINK),
    }
    draw_text(
        &format!("LEVEL {}", g.level + 1),
        r.x + r.w - 85.,
        header_y,
        17.,
        WHITE,
    );
    for i in 0..g.lives.min(4) {
        draw_part(
            &a.life,
            r.x + i as f32 * unit * 1.35,
            r.y + r.h + 7.,
            unit,
            unit,
            Rect::new(0., 0., 14., 14.),
        );
    }
    for i in 0..g.level.min(7) {
        draw_part(
            &a.fruit,
            r.x + r.w - (i as f32 + 1.) * unit,
            r.y + r.h + 7.,
            unit,
            unit,
            Rect::new((i % 8) as f32 * 14., 0., 14., 14.),
        );
    }
    if g.mode == Screen::Ready {
        draw_center("READY!", r.y + r.h * 0.61, 24., YELLOW);
    }
}

fn draw_pacman(g: &Game, a: &Assets, board: Rect, unit: f32) {
    let x = board.x + g.player.x / MAP_W as f32 * board.w;
    let y = board.y + (MAP_H as f32 - g.player.y) / MAP_H as f32 * board.h;
    let phase = get_time().rem_euclid(0.20);
    let frame = if phase < 0.05 {
        0.
    } else if phase < 0.10 {
        1.
    } else if phase < 0.15 {
        2.
    } else {
        3.
    };
    draw_part(
        &a.pacman,
        x - unit * 0.5,
        y - unit * 0.5,
        unit,
        unit,
        Rect::new(frame * 13., g.player_dir.sprite_row() * 13., 13., 13.),
    );
}

fn draw_ghost(g: &Ghost, a: &Assets, board: Rect, unit: f32, fright_clock: f32) {
    let x = board.x + g.pos.x / MAP_W as f32 * board.w;
    let y = board.y + (MAP_H as f32 - g.pos.y) / MAP_H as f32 * board.h;
    if g.mode == Mode::Dead {
        draw_part(
            &a.eyes,
            x - unit * 0.5,
            y - unit * 0.5,
            unit,
            unit,
            Rect::new(eye_row(g.dir) * 14., 0., 14., 14.),
        );
        return;
    }
    if g.mode == Mode::Frightened {
        let flash = fright_clock < 2.;
        let frame = if flash && get_time().rem_euclid(0.2) < 0.1 {
            2.
        } else if flash {
            3.
        } else if get_time().rem_euclid(0.3) < 0.15 {
            0.
        } else {
            1.
        };
        draw_part(
            &a.frightened,
            x - unit * 0.5,
            y - unit * 0.5,
            unit,
            unit,
            Rect::new(frame * 14., 0., 14., 14.),
        );
    } else {
        let index = match g.id {
            GhostId::Blinky => 0,
            GhostId::Pinky => 1,
            GhostId::Inky => 2,
            GhostId::Clyde => 3,
        };
        let frame = if get_time().rem_euclid(0.25) < 0.125 {
            0.
        } else {
            1.
        };
        draw_part(
            &a.ghosts[index],
            x - unit * 0.5,
            y - unit * 0.5,
            unit,
            unit,
            Rect::new(0., frame * 14., 14., 14.),
        );
    }
    draw_part(
        &a.eyes,
        x - unit * 0.5,
        y - unit * 0.5,
        unit,
        unit,
        Rect::new(eye_row(g.dir) * 14., 0., 14., 14.),
    );
}

fn eye_row(dir: Dir) -> f32 {
    match dir {
        Dir::Right => 0.,
        Dir::Up => 1.,
        Dir::Left => 2.,
        Dir::Down => 3.,
    }
}

pub(crate) fn draw_game_over(g: &Game, a: &Assets) {
    draw_game(g, a);
    draw_overlay();
    let r = board_rect();
    let title = if g.play_mode == PlayMode::TimeAttack && g.time_left == 0. {
        "TIME UP"
    } else {
        "GAME OVER"
    };
    draw_center(title, r.y + r.h * 0.48, 34., RED);
    draw_center("ENTER: TITLE     L: RECORDS", r.y + r.h * 0.57, 18., WHITE);
}

pub(crate) fn draw_overlay() {
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 190),
    );
}

pub(crate) fn draw_sprite_center(texture: &Texture2D, x: f32, y: f32, scale: f32) {
    let width = texture.width() * scale;
    let height = texture.height() * scale;
    draw_texture(texture, x - width / 2., y - height / 2., WHITE);
}

fn draw_part(texture: &Texture2D, x: f32, y: f32, width: f32, height: f32, source: Rect) {
    draw_texture_ex(
        texture,
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            source: Some(source),
            ..Default::default()
        },
    );
}

fn draw_center(text: &str, y: f32, size: f32, color: Color) {
    let metrics = measure_text(text, None, size as u16, 1.);
    draw_text(text, (screen_width() - metrics.width) * 0.5, y, size, color);
}
