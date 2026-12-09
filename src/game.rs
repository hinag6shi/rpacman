use crate::{storage::*, types::*};
use ::rand::seq::SliceRandom;
use macroquad::{audio::*, prelude::*};

fn map_template() -> Vec<Vec<char>> {
    MAP_TEXT
        .lines()
        .filter(|l| l.len() == MAP_W)
        .take(MAP_H)
        .map(|l| l.chars().collect())
        .collect()
}
fn ghost(id: GhostId, pos: Vec2, home: bool) -> Ghost {
    let dir = match id {
        GhostId::Blinky => Dir::Left,
        GhostId::Pinky => Dir::Down,
        GhostId::Inky | GhostId::Clyde => Dir::Up,
    };
    Ghost {
        id,
        pos,
        dir,
        mode: Mode::Scatter,
        home,
        released: false,
        leaving: false,
    }
}
fn ghost_index(id: GhostId) -> usize {
    match id {
        GhostId::Blinky => 0,
        GhostId::Pinky => 1,
        GhostId::Inky => 2,
        GhostId::Clyde => 3,
    }
}

impl Game {
    pub(crate) fn new() -> Self {
        let map = map_template();
        let mut g = Self {
            eaten: vec![vec![false; MAP_W]; MAP_H],
            dots_left: map
                .iter()
                .flatten()
                .filter(|&&c| c == '.' || c == 'o' || c == 'B')
                .count() as u32,
            map,
            player: vec2(14., 7.5),
            player_dir: Dir::Left,
            wanted: Dir::Left,
            ghosts: vec![],
            score: 0,
            high_score: read_highscore(),
            records: read_records(),
            lives: 4,
            level: 0,
            mode: Screen::Title,
            mode_clock: 0.,
            fright_clock: 0.,
            fright_duration: 0.,
            fright_eaten: 0,
            ready_clock: 0.,
            fruit_clock: 0.,
            fruit_kind: None,
            fruit_lifetime: 0.,
            dots_eaten: 0,
            sound_muted: false,
            siren_playing: false,
            last_dot_sound: 0.,
            selected_mode: PlayMode::Classic,
            play_mode: PlayMode::Classic,
            time_left: 120.,
            hunt_captured: [false; 4],
        };
        g.reset_ghosts();
        g
    }
    fn reset_ghosts(&mut self) {
        self.ghosts = vec![
            ghost(GhostId::Blinky, vec2(14., 19.5), false),
            ghost(GhostId::Pinky, vec2(14., 16.5), true),
            ghost(GhostId::Inky, vec2(12., 16.5), true),
            ghost(GhostId::Clyde, vec2(16., 16.5), true),
        ];
        self.mode_clock = 0.;
        self.fright_clock = 0.;
        self.fright_eaten = 0;
        self.hunt_captured = [false; 4];
    }
    pub(crate) fn start(&mut self, assets: &Assets) {
        self.play_mode = self.selected_mode;
        self.level = 0;
        self.score = 0;
        self.lives = 4;
        self.time_left = 120.;
        self.high_score = read_highscore();
        self.new_level(assets);
    }
    fn new_level(&mut self, assets: &Assets) {
        self.map = map_template();
        self.eaten = vec![vec![false; MAP_W]; MAP_H];
        self.dots_left = self
            .map
            .iter()
            .flatten()
            .filter(|&&c| c == '.' || c == 'o' || c == 'B')
            .count() as u32;
        self.dots_eaten = 0;
        self.player = vec2(14., 7.5);
        self.player_dir = Dir::Left;
        self.wanted = Dir::Left;
        self.fruit_clock = 0.;
        self.fruit_kind = None;
        self.reset_ghosts();
        self.mode = Screen::Ready;
        self.ready_clock = 4.3;
        self.play_once(&assets.start_sfx);
    }
    fn play_once(&self, sound: &Sound) {
        if !self.sound_muted {
            play_sound_once(sound);
        }
    }
    fn cell_at(&self, p: Vec2) -> char {
        if p.x < 0. || p.x >= MAP_W as f32 || p.y < 0. || p.y > MAP_H as f32 {
            return 'T';
        }
        let x = p.x.floor() as usize;
        let row = (MAP_H as f32 - p.y.ceil()).clamp(0., (MAP_H - 1) as f32) as usize;
        self.map[row][x]
    }
    fn is_wall(&self, p: Vec2) -> bool {
        self.cell_at(p) == 'X'
    }
    fn can_move(&self, p: Vec2, d: Dir) -> bool {
        !self.is_wall(p + d.vec())
    }
    fn nearest_center(v: f32) -> f32 {
        v.floor() + 0.5
    }
    fn at_center(p: Vec2) -> bool {
        (p.x - Self::nearest_center(p.x)).abs() < 0.035
            && (p.y - Self::nearest_center(p.y)).abs() < 0.035
    }
    fn distance_to_next_center(value: f32, positive: bool) -> f32 {
        let target = if positive {
            (value - 0.5).floor() + 1.5
        } else {
            (value - 0.5).ceil() - 0.5
        };
        (target - value).abs()
    }
    pub(crate) fn tick(&mut self, dt: f32, assets: &Assets) {
        if self.mode == Screen::Ready {
            self.ready_clock -= dt;
            if self.ready_clock <= 0. {
                self.mode = Screen::Playing;
                self.start_siren(assets);
            }
            return;
        }
        if self.mode != Screen::Playing {
            return;
        }
        if self.play_mode == PlayMode::TimeAttack {
            self.time_left = (self.time_left - dt).max(0.);
            if self.time_left == 0. {
                self.finish_game(assets);
                return;
            }
        }
        if self.fright_clock > 0. {
            self.fright_clock = (self.fright_clock - dt).max(0.);
            if self.fright_clock == 0. {
                for g in &mut self.ghosts {
                    if g.mode == Mode::Frightened {
                        g.mode = Mode::Chase;
                    }
                }
                if self.play_mode == PlayMode::GhostHunt {
                    for g in &mut self.ghosts {
                        if g.home && self.hunt_captured[ghost_index(g.id)] {
                            g.released = false;
                        }
                    }
                }
                self.play_siren(assets);
            }
        } else {
            self.mode_clock += dt;
            self.update_chase_scatter(assets);
        }
        if self.fruit_kind.is_some() {
            self.fruit_lifetime -= dt;
            if self.fruit_lifetime <= 0. {
                self.fruit_kind = None;
            }
        } else {
            self.fruit_clock += dt;
        }
        self.move_player(dt, assets);
        self.move_ghosts(dt);
        self.check_collisions(assets);
        if self.dots_left == 0 {
            self.level += 1;
            self.stop_siren(assets);
            self.play_once(&assets.intermission);
            self.new_level(assets);
        }
        self.update_high_score();
    }
    fn update_high_score(&mut self) {
        if self.score > self.high_score {
            self.high_score = self.score;
            save_highscore(self.score);
        }
    }
    fn finish_game(&mut self, assets: &Assets) {
        self.stop_siren(assets);
        self.update_high_score();
        self.mode = Screen::GameOver;
        self.records = save_record(Record {
            score: self.score,
            level: self.level + 1,
        });
    }
    fn move_player(&mut self, dt: f32, assets: &Assets) {
        // Turns are buffered and applied only at cell centers. Movement is clamped
        // to the next center so a frame cannot skip the turn point.
        let centered = Self::at_center(self.player);
        if centered {
            self.player.x = Self::nearest_center(self.player.x);
            self.player.y = Self::nearest_center(self.player.y);
            if self.wanted != self.player_dir && self.can_move(self.player, self.wanted) {
                self.player_dir = self.wanted;
            }
            if !self.can_move(self.player, self.player_dir) {
                return;
            }
        }
        let step = PACMAN_SPEED
            * if self.fright_clock > 0. {
                0.9
            } else if self.level == 0 {
                0.8
            } else {
                0.9
            }
            * dt;
        let dir = self.player_dir.vec();
        let distance = if dir.x != 0. {
            Self::distance_to_next_center(self.player.x, dir.x > 0.)
        } else {
            Self::distance_to_next_center(self.player.y, dir.y > 0.)
        };
        self.player += dir * step.min(distance);
        if self.player.x < 0. {
            self.player.x = MAP_W as f32;
        }
        if self.player.x > MAP_W as f32 {
            self.player.x = 0.;
        }
        let c = self.cell_at(self.player);
        let row = (MAP_H as f32 - self.player.y.ceil()).clamp(0., (MAP_H - 1) as f32) as usize;
        let col = self.player.x.floor().clamp(0., (MAP_W - 1) as f32) as usize;
        if (c == '.' || c == 'B' || c == 'o') && !self.eaten[row][col] {
            self.eaten[row][col] = true;
            self.dots_left = self.dots_left.saturating_sub(1);
            self.dots_eaten += 1;
            self.score += if c == 'o' { 50 } else { 10 };
            self.update_high_score();
            if c == 'o' {
                self.start_fright(assets);
            }
            if self.dots_eaten == 70 || self.dots_eaten == 170 {
                self.fruit_kind = Some(self.level.min(12) as usize);
                self.fruit_lifetime = 9.5;
                self.fruit_clock = 0.;
            }
            if !self.sound_muted && self.last_dot_sound < 0.01 {
                play_sound_once(&assets.eat_dot);
                self.last_dot_sound = 0.16;
            }
        }
        if self.fruit_kind.is_some() && self.player.distance(vec2(14., 13.5)) < 0.7 {
            let values = [
                100, 300, 500, 500, 700, 700, 1000, 1000, 2000, 2000, 3000, 3000, 5000,
            ];
            self.score += values[self.fruit_kind.unwrap()];
            self.fruit_kind = None;
            self.play_once(&assets.fruit_sfx);
        }
        self.last_dot_sound = (self.last_dot_sound - dt).max(0.);
    }
    fn start_fright(&mut self, assets: &Assets) {
        const DUR: [f32; 19] = [
            6., 5., 4., 3., 2., 5., 2., 2., 1., 5., 2., 1., 1., 3., 1., 1., 0., 1., 0.,
        ];
        self.fright_duration = DUR[self.level.min(18) as usize];
        self.fright_clock = self.fright_duration;
        if self.play_mode == PlayMode::GhostHunt {
            self.fright_duration = 6.;
            self.fright_clock = self.fright_duration;
            for ghost in &mut self.ghosts {
                if ghost.home && self.hunt_captured[ghost_index(ghost.id)] {
                    ghost.released = false;
                }
            }
            self.hunt_captured = [false; 4];
        }
        self.fright_eaten = 0;
        if self.fright_clock > 0. {
            for g in &mut self.ghosts {
                if g.mode != Mode::Dead {
                    g.mode = Mode::Frightened;
                    g.dir = g.dir.opposite();
                }
            }
            self.stop_siren(assets);
            self.play_once(&assets.fright);
        }
    }
    fn update_chase_scatter(&mut self, assets: &Assets) {
        let periods = [7., 20., 7., 20., 5., 20., 5.];
        let mut sum = 0.;
        let mut mode = Mode::Chase;
        for (i, d) in periods.iter().enumerate() {
            sum += d;
            if self.mode_clock < sum {
                mode = if i % 2 == 0 {
                    Mode::Scatter
                } else {
                    Mode::Chase
                };
                break;
            }
        }
        if self.mode_clock >= sum {
            mode = Mode::Chase;
        }
        if self.ghosts.iter().any(|g| g.mode == Mode::Frightened) {
            return;
        }
        let mut changed = false;
        for g in &mut self.ghosts {
            if g.mode != Mode::Dead && g.mode != mode {
                g.mode = mode;
                g.dir = g.dir.opposite();
                changed = true;
            }
        }
        if changed {
            self.play_siren(assets);
        }
    }
    fn ghost_target(&self, index: usize) -> Vec2 {
        let p = self.player;
        let d = self.player_dir.vec();
        let blinky = self.ghosts[0].pos;
        match self.ghosts[index].id {
            GhostId::Blinky => p,
            GhostId::Pinky => {
                if self.player_dir == Dir::Up {
                    p + vec2(-4., 4.)
                } else {
                    p + d * 4.
                }
            }
            GhostId::Inky => {
                let mut ahead = p + d * 2.;
                if self.player_dir == Dir::Up {
                    ahead.x -= 2.;
                }
                ahead + (ahead - blinky)
            }
            GhostId::Clyde => {
                if p.distance(self.ghosts[index].pos) >= 8. {
                    p
                } else {
                    vec2(0., -1.)
                }
            }
        }
    }
    fn ghost_corner(id: GhostId) -> Vec2 {
        match id {
            GhostId::Blinky => vec2(26., 34.),
            GhostId::Pinky => vec2(2., 34.),
            GhostId::Inky => vec2(27., -1.),
            GhostId::Clyde => vec2(0., -1.),
        }
    }
    fn release_ghosts(&mut self) {
        let dots_eaten = self.dots_eaten;
        for g in &mut self.ghosts {
            let need = match g.id {
                GhostId::Blinky => 0,
                GhostId::Pinky => 0,
                GhostId::Inky => 30,
                GhostId::Clyde => 60,
            };
            if g.home && !g.released && dots_eaten >= need {
                g.released = true;
                g.home = false;
                g.dir = Dir::Up;
                g.leaving = true;
            }
        }
    }
    fn move_ghosts(&mut self, dt: f32) {
        self.release_ghosts();
        for i in 0..self.ghosts.len() {
            let speed = if self.ghosts[i].mode == Mode::Dead {
                1.5 * PACMAN_SPEED
            } else if self.ghosts[i].home {
                0.4 * PACMAN_SPEED
            } else if self.ghosts[i].mode == Mode::Frightened {
                0.5 * PACMAN_SPEED
            } else if self.level == 0 {
                0.75 * PACMAN_SPEED
            } else {
                0.85 * PACMAN_SPEED
            };
            let mut gpos = self.ghosts[i].pos;
            if self.ghosts[i].leaving {
                gpos = vec2(14., (gpos.y + speed * dt).min(19.5));
                if gpos.y >= 19.5 {
                    self.ghosts[i].leaving = false;
                    self.ghosts[i].dir = Dir::Left;
                }
                self.ghosts[i].pos = gpos;
                continue;
            }
            if self.ghosts[i].home {
                let bob = if (get_time() * 4.0).sin() > 0.0 {
                    speed * dt
                } else {
                    -speed * dt
                };
                gpos.y = (gpos.y + bob).clamp(15.5, 17.5);
                self.ghosts[i].pos = gpos;
                continue;
            }
            if Self::at_center(gpos) {
                gpos.x = Self::nearest_center(gpos.x);
                gpos.y = Self::nearest_center(gpos.y);
                let mut dirs = vec![Dir::Up, Dir::Left, Dir::Down, Dir::Right];
                let reverse = self.ghosts[i].dir.opposite();
                dirs.retain(|d| *d != reverse);
                if self.ghosts[i].mode == Mode::Frightened {
                    dirs.shuffle(&mut ::rand::thread_rng());
                }
                let target = match self.ghosts[i].mode {
                    Mode::Scatter => Self::ghost_corner(self.ghosts[i].id),
                    Mode::Dead => vec2(13., 19.),
                    Mode::Frightened => vec2(-100., -100.),
                    Mode::Chase => self.ghost_target(i),
                };
                let current_cell = self.cell_at(gpos);
                let mut best = None;
                let mut bestdist = f32::MAX;
                for d in dirs {
                    if (current_cell == 'R' || current_cell == 'B')
                        && self.ghosts[i].mode != Mode::Dead
                        && (d == Dir::Up || d == Dir::Down)
                    {
                        continue;
                    }
                    let probe = gpos + d.vec();
                    if self.is_wall(probe) {
                        continue;
                    }
                    if self.ghosts[i].mode == Mode::Frightened {
                        best = Some(d);
                        break;
                    }
                    let dist = (probe - target).length_squared();
                    if dist < bestdist {
                        bestdist = dist;
                        best = Some(d);
                    }
                }
                // A corridor dead end has no legal non-reversing turn. Reverse only
                // when that is the sole exit, otherwise ghosts get stuck forever.
                self.ghosts[i].dir = best.unwrap_or_else(|| {
                    if !self.is_wall(gpos + reverse.vec()) {
                        reverse
                    } else {
                        self.ghosts[i].dir
                    }
                });
            }
            let dir = self.ghosts[i].dir;
            let distance = if dir.vec().x != 0. {
                Self::distance_to_next_center(gpos.x, dir.vec().x > 0.)
            } else {
                Self::distance_to_next_center(gpos.y, dir.vec().y > 0.)
            };
            let step = (speed * dt).min(distance);
            if Self::at_center(gpos) && !self.can_move(gpos, dir) {
                continue;
            }
            gpos += dir.vec() * step;
            if gpos.x < 0. {
                gpos.x = MAP_W as f32;
            }
            if gpos.x > MAP_W as f32 {
                gpos.x = 0.;
            }
            self.ghosts[i].pos = gpos;
            if self.ghosts[i].mode == Mode::Dead && gpos.distance(vec2(13., 19.)) < 0.7 {
                self.ghosts[i].pos = vec2(14., 16.5);
                self.ghosts[i].home = true;
                self.ghosts[i].released =
                    self.play_mode == PlayMode::GhostHunt && self.fright_clock > 0.;
                self.ghosts[i].mode = Mode::Scatter;
            }
        }
    }
    fn check_collisions(&mut self, assets: &Assets) {
        for g in &mut self.ghosts {
            if g.pos.distance(self.player) < 0.58 {
                if g.mode == Mode::Frightened {
                    self.fright_eaten = self.fright_eaten.saturating_add(1);
                    if self.play_mode == PlayMode::GhostHunt {
                        self.hunt_captured[ghost_index(g.id)] = true;
                    }
                    let points = 200u32
                        .checked_shl((self.fright_eaten - 1).min(3) as u32)
                        .unwrap_or(1600);
                    self.score += if self.play_mode == PlayMode::GhostHunt {
                        points * 2
                    } else {
                        points
                    };
                    if self.fright_eaten == 4 && self.lives < 6 {
                        self.lives += 1;
                        if !self.sound_muted {
                            play_sound_once(&assets.extra_life);
                        }
                    }
                    g.mode = Mode::Dead;
                    if !self.sound_muted {
                        play_sound_once(&assets.eat_ghost);
                    }
                } else if g.mode != Mode::Dead {
                    self.lives = self.lives.saturating_sub(1);
                    self.stop_siren(assets);
                    if !self.sound_muted {
                        play_sound_once(&assets.death);
                    }
                    if self.lives == 0 {
                        self.finish_game(assets);
                    } else {
                        self.player = vec2(14., 7.5);
                        self.player_dir = Dir::Left;
                        self.wanted = Dir::Left;
                        self.reset_ghosts();
                        self.mode = Screen::Ready;
                        self.ready_clock = 2.0;
                    }
                    return;
                }
            }
        }
    }
    pub(crate) fn start_siren(&mut self, assets: &Assets) {
        if !self.sound_muted && !self.siren_playing {
            play_sound(
                &assets.siren,
                PlaySoundParams {
                    looped: true,
                    volume: 0.55,
                },
            );
            self.siren_playing = true;
        }
    }
    pub(crate) fn stop_siren(&mut self, assets: &Assets) {
        if self.siren_playing {
            stop_sound(&assets.siren);
            self.siren_playing = false;
        }
    }
    fn play_siren(&mut self, assets: &Assets) {
        self.stop_siren(assets);
        self.start_siren(assets);
    }
}
