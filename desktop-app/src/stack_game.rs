use std::path::{Path, PathBuf};

pub const FIELD_W: f32 = 380.0;
pub const BASE_SLAB_W: f32 = 164.0;
pub const SLAB_H: f32 = 18.0;
pub const SLAB_GAP: f32 = 2.0;
pub const PERFECT_TOLERANCE: f32 = 4.0;
pub const MIN_SLAB_W: f32 = 8.0;
pub const BASE_SPEED: f32 = 165.0;
pub const MAX_BEST_SCORE: u32 = 9_999;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub x: f32,
    pub w: f32,
    pub index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallingPiece {
    pub x: f32,
    pub y_level: f32,
    pub w: f32,
    pub vy: f32,
    pub alpha: f32,
    pub index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DropOutcome {
    Perfect { streak: u32 },
    Trimmed { overlap_x: f32, overlap_w: f32, cut_x: f32, cut_w: f32 },
    Missed,
}

#[derive(Debug, Clone)]
pub struct StackGame {
    pub placed: Vec<Slab>,
    pub trim_pieces: Vec<FallingPiece>,
    pub active_x: f32,
    pub active_w: f32,
    pub moving_dir: f32,
    pub speed: f32,
    pub score: u32,
    pub best: u32,
    pub prev_best: u32,
    pub beat_best: bool,
    pub perfect_streak: u32,
    pub pulse_timer: f32,
    pub flash_timer: f32,
    pub camera_level: f32,
    pub game_over: bool,
    pub last_perfect_level: Option<u32>,
}

impl StackGame {
    pub fn new(best: u32) -> Self {
        let clamped_best = clamp_best_score(best);
        let mut game = Self {
            placed: Vec::new(),
            trim_pieces: Vec::new(),
            active_x: 0.0,
            active_w: BASE_SLAB_W,
            moving_dir: 1.0,
            speed: BASE_SPEED,
            score: 0,
            best: clamped_best,
            prev_best: clamped_best,
            beat_best: false,
            perfect_streak: 0,
            pulse_timer: 0.0,
            flash_timer: 0.0,
            camera_level: 0.0,
            game_over: false,
            last_perfect_level: None,
        };
        game.reset(clamped_best);
        game
    }

    pub fn reset(&mut self, best: u32) {
        let clamped = clamp_best_score(best.max(self.best));
        self.placed.clear();
        self.trim_pieces.clear();
        let base_x = (FIELD_W - BASE_SLAB_W) * 0.5;
        self.placed.push(Slab {
            x: base_x,
            w: BASE_SLAB_W,
            index: 0,
        });
        self.active_w = BASE_SLAB_W;
        self.active_x = 18.0;
        self.moving_dir = 1.0;
        self.speed = BASE_SPEED;
        self.score = 0;
        self.best = clamped;
        self.prev_best = clamped;
        self.beat_best = false;
        self.perfect_streak = 0;
        self.pulse_timer = 0.0;
        self.flash_timer = 0.0;
        self.camera_level = 0.0;
        self.game_over = false;
        self.last_perfect_level = None;
    }

    pub fn active_level(&self) -> f32 {
        self.placed.len() as f32
    }

    pub fn top_slab(&self) -> Slab {
        *self.placed.last().expect("stack always has base slab")
    }

    /// Advance animation physics by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);

        if !self.game_over {
            self.active_x += self.moving_dir * self.speed * dt;
            let min_x = 10.0;
            let max_x = (FIELD_W - self.active_w - 10.0).max(min_x);
            if self.active_x >= max_x {
                self.active_x = max_x;
                self.moving_dir = -1.0;
            } else if self.active_x <= min_x {
                self.active_x = min_x;
                self.moving_dir = 1.0;
            }
        }

        // Decay perfect pulse & streak flash
        self.pulse_timer = (self.pulse_timer - dt * 2.4).max(0.0);
        self.flash_timer = (self.flash_timer - dt * 0.95).max(0.0);

        // Smooth camera scrolling once tower exceeds 8 slabs
        let target_cam = (self.placed.len().saturating_sub(8)) as f32;
        self.camera_level += (target_cam - self.camera_level) * (dt * 7.5).min(1.0);

        // Update falling trim pieces
        for piece in &mut self.trim_pieces {
            piece.vy += 26.0 * dt;
            piece.y_level -= piece.vy * dt;
            piece.alpha = (piece.alpha - dt * 1.45).max(0.0);
        }
        self.trim_pieces.retain(|p| p.alpha > 0.02);
    }

    /// Drop the moving slab onto the top of the tower.
    pub fn drop_slab(&mut self) -> DropOutcome {
        if self.game_over {
            return DropOutcome::Missed;
        }

        let top = self.top_slab();
        let next_idx = self.placed.len() as u32;
        let outcome = compute_drop(top.x, top.w, self.active_x, self.active_w);

        match outcome {
            DropOutcome::Perfect { .. } => {
                self.perfect_streak += 1;
                self.score += 1;
                self.update_best();
                self.placed.push(Slab {
                    x: top.x,
                    w: top.w,
                    index: next_idx,
                });
                self.active_w = top.w;
                self.pulse_timer = 1.0;
                self.flash_timer = 1.0;
                self.last_perfect_level = Some(next_idx);
                self.spawn_next_mover(next_idx);
                DropOutcome::Perfect {
                    streak: self.perfect_streak,
                }
            }
            DropOutcome::Trimmed {
                overlap_x,
                overlap_w,
                cut_x,
                cut_w,
            } => {
                self.perfect_streak = 0;
                self.score += 1;
                self.update_best();
                self.placed.push(Slab {
                    x: overlap_x,
                    w: overlap_w,
                    index: next_idx,
                });
                self.trim_pieces.push(FallingPiece {
                    x: cut_x,
                    y_level: next_idx as f32,
                    w: cut_w,
                    vy: 0.4,
                    alpha: 1.0,
                    index: next_idx,
                });
                self.active_w = overlap_w;
                self.last_perfect_level = None;
                self.spawn_next_mover(next_idx);
                DropOutcome::Trimmed {
                    overlap_x,
                    overlap_w,
                    cut_x,
                    cut_w,
                }
            }
            DropOutcome::Missed => {
                self.perfect_streak = 0;
                self.trim_pieces.push(FallingPiece {
                    x: self.active_x,
                    y_level: next_idx as f32,
                    w: self.active_w,
                    vy: 0.8,
                    alpha: 1.0,
                    index: next_idx,
                });
                self.game_over = true;
                DropOutcome::Missed
            }
        }
    }

    fn update_best(&mut self) {
        if self.score > self.best {
            self.best = clamp_best_score(self.score);
            if self.score > self.prev_best {
                self.beat_best = true;
            }
        }
    }

    fn spawn_next_mover(&mut self, placed_idx: u32) {
        // Gentle progressive speed ramp
        let mult = (1.0 + self.score as f32 * 0.032).min(2.55);
        self.speed = BASE_SPEED * mult;

        // Alternate starting side cleanly so gameplay feels fair and rhythmic
        if placed_idx % 2 == 1 {
            self.active_x = (FIELD_W - self.active_w - 14.0).max(14.0);
            self.moving_dir = -1.0;
        } else {
            self.active_x = 14.0;
            self.moving_dir = 1.0;
        }
    }
}

/// Pure slicing calculation for dropping a moving slab onto a base slab.
pub fn compute_drop(base_x: f32, base_w: f32, active_x: f32, active_w: f32) -> DropOutcome {
    let delta = active_x - base_x;
    if delta.abs() <= PERFECT_TOLERANCE {
        return DropOutcome::Perfect { streak: 1 };
    }

    let left = base_x.max(active_x);
    let right = (base_x + base_w).min(active_x + active_w);
    let overlap_w = right - left;

    if overlap_w < MIN_SLAB_W {
        return DropOutcome::Missed;
    }

    let (cut_x, cut_w) = if active_x < base_x {
        (active_x, base_x - active_x)
    } else {
        (base_x + base_w, (active_x + active_w) - (base_x + base_w))
    };

    DropOutcome::Trimmed {
        overlap_x: left,
        overlap_w,
        cut_x,
        cut_w: cut_w.max(0.0),
    }
}

pub fn clamp_best_score(raw: u32) -> u32 {
    raw.min(MAX_BEST_SCORE)
}

pub fn parse_best_score(raw: &str) -> u32 {
    raw.trim()
        .parse::<u32>()
        .map(clamp_best_score)
        .unwrap_or(0)
}

pub fn best_score_path() -> Option<PathBuf> {
    home_dir().map(|h| h.join(".antico").join("stack_best.txt"))
}

pub fn load_best_score(path: &Path) -> u32 {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| parse_best_score(&s))
        .unwrap_or(0)
}

pub fn save_best_score(path: &Path, best: u32) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let clamped = clamp_best_score(best);
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, format!("{clamped}\n"))?;
    let _ = std::fs::rename(&tmp, path).or_else(|_| std::fs::write(path, format!("{clamped}\n")));
    Ok(())
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_hit_within_tolerance_does_not_shrink() {
        let mut game = StackGame::new(0);
        let base = game.top_slab();
        game.active_x = base.x + 3.5;
        game.active_w = base.w;
        let outcome = game.drop_slab();
        assert_eq!(outcome, DropOutcome::Perfect { streak: 1 });
        assert_eq!(game.top_slab().x, base.x);
        assert_eq!(game.top_slab().w, base.w);
        assert_eq!(game.score, 1);
        assert_eq!(game.perfect_streak, 1);

        // Second consecutive perfect hit builds streak
        game.active_x = base.x - 4.0;
        let outcome2 = game.drop_slab();
        assert_eq!(outcome2, DropOutcome::Perfect { streak: 2 });
        assert_eq!(game.perfect_streak, 2);
        assert_eq!(game.score, 2);
    }

    #[test]
    fn partial_left_overhang_slices_left_side() {
        let base_x = 100.0;
        let base_w = 120.0;
        let outcome = compute_drop(base_x, base_w, 75.0, 120.0);
        assert_eq!(
            outcome,
            DropOutcome::Trimmed {
                overlap_x: 100.0,
                overlap_w: 95.0,
                cut_x: 75.0,
                cut_w: 25.0,
            }
        );
    }

    #[test]
    fn partial_right_overhang_slices_right_side() {
        let base_x = 100.0;
        let base_w = 120.0;
        let outcome = compute_drop(base_x, base_w, 130.0, 120.0);
        assert_eq!(
            outcome,
            DropOutcome::Trimmed {
                overlap_x: 130.0,
                overlap_w: 90.0,
                cut_x: 220.0,
                cut_w: 30.0,
            }
        );
    }

    #[test]
    fn total_miss_and_tiny_sliver_end_game() {
        assert_eq!(compute_drop(100.0, 120.0, 260.0, 120.0), DropOutcome::Missed);
        assert_eq!(compute_drop(100.0, 120.0, 215.0, 120.0), DropOutcome::Missed);

        let mut game = StackGame::new(5);
        game.active_x = 340.0;
        let out = game.drop_slab();
        assert_eq!(out, DropOutcome::Missed);
        assert!(game.game_over);
        assert_eq!(game.best, 5);
    }

    #[test]
    fn high_score_clamps_and_round_trips() {
        assert_eq!(parse_best_score("41\n"), 41);
        assert_eq!(parse_best_score("999999"), MAX_BEST_SCORE);
        assert_eq!(parse_best_score("-5"), 0);
        assert_eq!(parse_best_score("nope"), 0);

        let path = std::env::temp_dir().join(format!("antico-stack-test-{}.txt", std::process::id()));
        save_best_score(&path, 12_345).unwrap();
        assert_eq!(load_best_score(&path), MAX_BEST_SCORE);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn partial_hit_resets_perfect_streak_and_spawns_trim_piece() {
        let mut game = StackGame::new(0);
        let base = game.top_slab();
        game.active_x = base.x + 1.0;
        assert_eq!(game.drop_slab(), DropOutcome::Perfect { streak: 1 });

        game.active_x = base.x + 28.0;
        let out = game.drop_slab();
        assert!(matches!(out, DropOutcome::Trimmed { .. }));
        assert_eq!(game.perfect_streak, 0);
        assert_eq!(game.trim_pieces.len(), 1);
        assert_eq!(game.best, 2);
    }
}
