use macroquad::{audio::*, prelude::*};

pub(crate) const MAP_TEXT: &str = include_str!("../assets/maps/classic.txt");
pub(crate) const MAP_W: usize = 28;
pub(crate) const MAP_H: usize = 31;
pub(crate) const UNIT: f32 = 8.0;
pub(crate) const PACMAN_SPEED: f32 = 75.757_58 / UNIT;
pub(crate) const MAX_RECORDS: usize = 15;

#[derive(Clone, Copy)]
pub(crate) struct Record {
    pub(crate) score: u32,
    pub(crate) level: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Screen {
    Title,
    Records,
    Ready,
    Playing,
    Paused,
    GameOver,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlayMode {
    Classic,
    TimeAttack,
    GhostHunt,
}
impl PlayMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Classic => "CLASSIC",
            Self::TimeAttack => "TIME ATTACK",
            Self::GhostHunt => "GHOST HUNT",
        }
    }
    pub(crate) fn next(self, direction: i8) -> Self {
        let index = match self {
            Self::Classic => 0,
            Self::TimeAttack => 1,
            Self::GhostHunt => 2,
        };
        match (index as i8 + direction).rem_euclid(3) {
            0 => Self::Classic,
            1 => Self::TimeAttack,
            _ => Self::GhostHunt,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Scatter,
    Chase,
    Frightened,
    Dead,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GhostId {
    Blinky,
    Pinky,
    Inky,
    Clyde,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dir {
    Up,
    Left,
    Down,
    Right,
}

impl Dir {
    pub(crate) fn vec(self) -> Vec2 {
        match self {
            Dir::Up => vec2(0., 1.),
            Dir::Left => vec2(-1., 0.),
            Dir::Down => vec2(0., -1.),
            Dir::Right => vec2(1., 0.),
        }
    }
    pub(crate) fn opposite(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Left => Dir::Right,
            Dir::Down => Dir::Up,
            Dir::Right => Dir::Left,
        }
    }
    pub(crate) fn sprite_row(self) -> f32 {
        match self {
            Dir::Right => 0.,
            Dir::Up => 1.,
            Dir::Left => 2.,
            Dir::Down => 3.,
        }
    }
}

pub(crate) struct Ghost {
    pub(crate) id: GhostId,
    pub(crate) pos: Vec2,
    pub(crate) dir: Dir,
    pub(crate) mode: Mode,
    pub(crate) home: bool,
    pub(crate) released: bool,
    pub(crate) leaving: bool,
}
pub(crate) struct Assets {
    pub(crate) maze: Texture2D,
    pub(crate) pacman: Texture2D,
    pub(crate) ghosts: [Texture2D; 4],
    pub(crate) frightened: Texture2D,
    pub(crate) eyes: Texture2D,
    pub(crate) fruit: Texture2D,
    pub(crate) life: Texture2D,
    pub(crate) paused: Texture2D,
    pub(crate) siren: Sound,
    pub(crate) start_sfx: Sound,
    pub(crate) eat_dot: Sound,
    pub(crate) fright: Sound,
    pub(crate) eat_ghost: Sound,
    pub(crate) extra_life: Sound,
    pub(crate) death: Sound,
    pub(crate) fruit_sfx: Sound,
    pub(crate) intermission: Sound,
}

pub(crate) struct Game {
    pub(crate) map: Vec<Vec<char>>,
    pub(crate) eaten: Vec<Vec<bool>>,
    pub(crate) dots_left: u32,
    pub(crate) player: Vec2,
    pub(crate) player_dir: Dir,
    pub(crate) wanted: Dir,
    pub(crate) ghosts: Vec<Ghost>,
    pub(crate) score: u32,
    pub(crate) high_score: u32,
    pub(crate) records: Vec<Record>,
    pub(crate) lives: u8,
    pub(crate) level: u32,
    pub(crate) mode: Screen,
    pub(crate) mode_clock: f32,
    pub(crate) fright_clock: f32,
    pub(crate) fright_duration: f32,
    pub(crate) fright_eaten: u8,
    pub(crate) ready_clock: f32,
    pub(crate) fruit_clock: f32,
    pub(crate) fruit_kind: Option<usize>,
    pub(crate) fruit_lifetime: f32,
    pub(crate) dots_eaten: u32,
    pub(crate) sound_muted: bool,
    pub(crate) siren_playing: bool,
    pub(crate) last_dot_sound: f32,
    pub(crate) selected_mode: PlayMode,
    pub(crate) play_mode: PlayMode,
    pub(crate) time_left: f32,
    pub(crate) hunt_captured: [bool; 4],
}
