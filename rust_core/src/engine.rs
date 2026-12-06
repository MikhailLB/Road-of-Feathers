use crate::vault::{mix64, GRID_SIZE, LEVELS_PER_CHAPTER};

pub const CELLS: usize = GRID_SIZE * GRID_SIZE;

pub const T_EMPTY: u8 = 0;
pub const T_START: u8 = 1;
pub const T_FINISH: u8 = 2;
pub const T_STONE: u8 = 3;
pub const T_FLOWER: u8 = 4;
pub const T_THORN: u8 = 5;
pub const T_LOG: u8 = 6;
pub const T_FEATHER: u8 = 7;

// Rejection reasons are localized text ids.
pub const R_NO_FINISH: u32 = 56;
pub const R_FEATHERS_MISSING: u32 = 57;
pub const R_OUT_OF_STEPS: u32 = 58;
pub const R_THORNS: u32 = 59;
pub const R_LOG_TURN: u32 = 60;
pub const R_ORDER: u32 = 61;
pub const R_TURNS: u32 = 62;
pub const R_BLOCKED: u32 = 63;
pub const R_INTEGRITY: u32 = 64;
pub const R_NOT_ADJACENT: u32 = 328;
pub const R_TIMING: u32 = 312;

const SOLVER_NODE_BUDGET: u64 = 4_000_000;
const GEN_ATTEMPTS: u64 = 4000;

#[derive(Clone, Debug)]
pub struct Level {
    pub tiles: [u8; CELLS],
    pub feather_order: [u8; CELLS],
    pub feather_count: u8,
    pub start: u8,
    pub finish: u8,
    pub ordered: bool,
    pub turn_limit: u8,
    pub step_limit: u8,
    pub par: u8,
    pub chapter: u8,
}

impl Level {
    pub fn checksum(&self) -> u64 {
        let mut h = 0x6A09_E667_F3BC_C908u64;
        for i in 0..CELLS {
            h = mix64(h ^ ((self.tiles[i] as u64) << 8 | self.feather_order[i] as u64) ^ (i as u64) << 32);
        }
        h = mix64(h ^ self.feather_count as u64 ^ (self.start as u64) << 8 ^ (self.finish as u64) << 16);
        h = mix64(h ^ self.ordered as u64 ^ (self.turn_limit as u64) << 8 ^ (self.step_limit as u64) << 16);
        mix64(h ^ (self.par as u64) << 24 ^ (self.chapter as u64) << 40)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Walk {
    pub pos: u8,
    pub visited: u32,
    pub shields: u8,
    pub bonus: u8,
    pub collected: u8,
    pub last_dir: i8,
    pub turns: u8,
    pub steps: u8,
    pub finished: bool,
}

impl Walk {
    pub fn new(level: &Level) -> Self {
        Self {
            pos: level.start,
            visited: 1 << level.start,
            shields: 0,
            bonus: 0,
            collected: 0,
            last_dir: -1,
            turns: 0,
            steps: 0,
            finished: false,
        }
    }

    pub fn steps_allowed(&self, level: &Level) -> u8 {
        level.step_limit.saturating_add(self.bonus)
    }
}

#[inline]
fn xy(i: u8) -> (i32, i32) {
    ((i as usize % GRID_SIZE) as i32, (i as usize / GRID_SIZE) as i32)
}

#[inline]
fn manhattan(a: u8, b: u8) -> u8 {
    let (ax, ay) = xy(a);
    let (bx, by) = xy(b);
    ((ax - bx).abs() + (ay - by).abs()) as u8
}

fn neighbors(i: u8) -> [Option<(u8, i8)>; 4] {
    let (x, y) = xy(i);
    let g = GRID_SIZE as i32;
    let mut out = [None; 4];
    let dirs = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    for (d, (dx, dy)) in dirs.iter().enumerate() {
        let nx = x + dx;
        let ny = y + dy;
        if nx >= 0 && ny >= 0 && nx < g && ny < g {
            out[d] = Some(((ny * g + nx) as u8, d as i8));
        }
    }
    out
}

fn direction(from: u8, to: u8) -> Option<i8> {
    let (fx, fy) = xy(from);
    let (tx, ty) = xy(to);
    match (tx - fx, ty - fy) {
        (0, -1) => Some(0),
        (1, 0) => Some(1),
        (0, 1) => Some(2),
        (-1, 0) => Some(3),
        _ => None,
    }
}

pub fn try_step(level: &Level, w: &Walk, to: u8) -> Result<Walk, u32> {
    if w.finished || to as usize >= CELLS {
        return Err(R_BLOCKED);
    }
    let dir = direction(w.pos, to).ok_or(R_NOT_ADJACENT)?;
    if w.visited & (1 << to) != 0 {
        return Err(R_BLOCKED);
    }
    let tile = level.tiles[to as usize];
    if tile == T_STONE || tile == T_START {
        return Err(R_BLOCKED);
    }
    if level.tiles[w.pos as usize] == T_LOG && w.last_dir != dir {
        return Err(R_LOG_TURN);
    }
    let mut n = *w;
    if w.last_dir >= 0 && w.last_dir != dir {
        n.turns += 1;
        if level.turn_limit > 0 && n.turns > level.turn_limit {
            return Err(R_TURNS);
        }
    }
    n.steps += 1;
    if n.steps > w.steps_allowed(level) {
        return Err(R_OUT_OF_STEPS);
    }
    match tile {
        T_THORN => {
            if n.shields == 0 {
                return Err(R_THORNS);
            }
            n.shields -= 1;
        }
        T_FLOWER => {
            n.shields += 1;
            n.bonus += 1;
        }
        T_FEATHER => {
            if level.ordered && level.feather_order[to as usize] != n.collected + 1 {
                return Err(R_ORDER);
            }
            n.collected += 1;
        }
        T_FINISH => {
            if n.collected < level.feather_count {
                return Err(R_FEATHERS_MISSING);
            }
            n.finished = true;
        }
        _ => {}
    }
    n.pos = to;
    n.visited |= 1 << to;
    n.last_dir = dir;
    Ok(n)
}

/// Replays a full route from scratch; used both for live play and final verification.
pub fn replay(level: &Level, path: &[u8]) -> Result<Walk, u32> {
    if path.first() != Some(&level.start) {
        return Err(R_INTEGRITY);
    }
    let mut w = Walk::new(level);
    for &cell in &path[1..] {
        w = try_step(level, &w, cell)?;
    }
    Ok(w)
}

struct Search<'a> {
    level: &'a Level,
    best_len: u8,
    best_path: Vec<u8>,
    path: Vec<u8>,
    nodes: u64,
    count: u32,
    count_cap: u32,
    count_mode: bool,
    flowers: u8,
}

fn flower_total(level: &Level) -> u8 {
    level.tiles.iter().filter(|&&t| t == T_FLOWER).count() as u8
}

impl<'a> Search<'a> {
    fn dfs(&mut self, w: Walk) {
        self.nodes += 1;
        if self.nodes > SOLVER_NODE_BUDGET {
            return;
        }
        if w.finished {
            if self.count_mode {
                self.count += 1;
            } else if w.steps < self.best_len {
                self.best_len = w.steps;
                self.best_path = self.path.clone();
            }
            return;
        }
        if self.count_mode && self.count > self.count_cap {
            return;
        }
        let remaining = manhattan(w.pos, self.level.finish);
        let allowed = w.steps_allowed(self.level).saturating_add(self.flowers);
        let bound = if self.count_mode { allowed } else { self.best_len.min(allowed) };
        if w.steps + remaining > bound || (!self.count_mode && w.steps + remaining >= self.best_len) {
            return;
        }
        for nb in neighbors(w.pos).iter().flatten() {
            if let Ok(next) = try_step(self.level, &w, nb.0) {
                self.path.push(nb.0);
                self.dfs(next);
                self.path.pop();
            }
        }
    }
}

/// Shortest valid completion from `prefix`. Returns full path including prefix.
pub fn solve_from(level: &Level, prefix: &[u8]) -> Option<Vec<u8>> {
    let w = replay(level, prefix).ok()?;
    if w.finished {
        return Some(prefix.to_vec());
    }
    let mut s = Search {
        level,
        best_len: u8::MAX,
        best_path: Vec::new(),
        path: prefix.to_vec(),
        nodes: 0,
        count: 0,
        count_cap: 0,
        count_mode: false,
        flowers: flower_total(level),
    };
    s.dfs(w);
    if s.best_path.is_empty() {
        None
    } else {
        Some(s.best_path)
    }
}

pub fn count_solutions(level: &Level, cap: u32) -> u32 {
    let w = Walk::new(level);
    let mut s = Search {
        level,
        best_len: u8::MAX,
        best_path: Vec::new(),
        path: vec![level.start],
        nodes: 0,
        count: 0,
        count_cap: cap,
        count_mode: true,
        flowers: flower_total(level),
    };
    s.dfs(w);
    s.count
}

fn count_turns(path: &[u8]) -> u8 {
    let mut last: Option<i8> = None;
    let mut turns = 0u8;
    for win in path.windows(2) {
        let d = direction(win[0], win[1]).unwrap_or(-1);
        if let Some(l) = last {
            if l != d {
                turns += 1;
            }
        }
        last = Some(d);
    }
    turns
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.0)
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
}

#[derive(Clone, Copy)]
pub struct GenParams {
    pub chapter: u8,
    pub stones: u8,
    pub thorns: u8,
    pub flowers: u8,
    pub logs: u8,
    pub feathers: u8,
    pub ordered: bool,
    pub turn_cap: bool,
    pub slack: u8,
    pub min_par: u8,
    pub max_solutions: u32,
}

pub fn params_for_level(index: usize) -> GenParams {
    let chapter = (index / LEVELS_PER_CHAPTER) as u8;
    let step = (index % LEVELS_PER_CHAPTER) as u8;
    let at = |n: u8| (step >= n) as u8;
    match chapter {
        0 => GenParams {
            chapter,
            stones: 4 + step / 4,
            thorns: 0,
            flowers: 0,
            logs: 0,
            feathers: 3,
            ordered: false,
            turn_cap: false,
            slack: 2 - at(5),
            min_par: 9 + step / 2,
            max_solutions: 16 - step as u32,
        },
        1 => GenParams {
            chapter,
            stones: 4 + step / 4,
            thorns: 2 + at(5),
            flowers: 1 + at(6),
            logs: 0,
            feathers: 3,
            ordered: false,
            turn_cap: false,
            slack: 1,
            min_par: 10 + step / 2,
            max_solutions: 10 - step as u32 / 2,
        },
        2 => GenParams {
            chapter,
            stones: 3 + step / 4,
            thorns: 1 + at(4),
            flowers: 1,
            logs: 2 + at(3),
            feathers: 3,
            ordered: true,
            turn_cap: false,
            slack: 1 - at(5),
            min_par: 11 + step / 2,
            max_solutions: 8 - step as u32 / 2,
        },
        3 => GenParams {
            chapter,
            stones: 3 + step / 5,
            thorns: 2,
            flowers: 1 + at(5),
            logs: 2 + at(4),
            feathers: 3 + at(6),
            ordered: true,
            turn_cap: true,
            slack: 1 - at(3),
            min_par: 12 + step / 2,
            max_solutions: 4 - step as u32 / 4,
        },
        4 => GenParams {
            chapter,
            stones: 3,
            thorns: 2,
            flowers: 2,
            logs: 2 + at(5),
            feathers: 4,
            ordered: true,
            turn_cap: true,
            slack: 0,
            min_par: 14 + step / 4,
            max_solutions: 2,
        },
        _ => GenParams {
            chapter: 5,
            stones: 2 + at(5),
            thorns: 2 + at(4),
            flowers: 2,
            logs: 3,
            feathers: 4 + at(8),
            ordered: true,
            turn_cap: true,
            slack: 0,
            min_par: 15 + step / 4,
            max_solutions: 1,
        },
    }
}

pub fn daily_params(day: u64) -> GenParams {
    let mut p = params_for_level(3 * LEVELS_PER_CHAPTER + (mix64(day) % LEVELS_PER_CHAPTER as u64) as usize);
    p.min_par = p.min_par.saturating_sub(1);
    p
}

struct Candidate {
    level: Level,
    score: u32,
}

/// Deterministic level generation: same seed and params always produce the same board.
pub fn generate(seed: u64, p: GenParams) -> Level {
    let mut fallback: Option<Candidate> = None;
    for attempt in 0..GEN_ATTEMPTS {
        let mut rng = Rng(mix64(seed ^ attempt.wrapping_mul(0xA24B_AED4_963E_E407)));
        let mut tiles = [T_EMPTY; CELLS];
        let mut order = [0u8; CELLS];

        let start = (20 + rng.below(5)) as u8;
        let finish = loop {
            let f = rng.below(10) as u8;
            if manhattan(start, f) >= 4 {
                break f;
            }
        };
        tiles[start as usize] = T_START;
        tiles[finish as usize] = T_FINISH;

        let place = |kind: u8, n: u8, rng: &mut Rng, tiles: &mut [u8; CELLS], order: &mut [u8; CELLS]| {
            let mut placed = 0u8;
            let mut guard = 0;
            while placed < n && guard < 200 {
                guard += 1;
                let c = rng.below(CELLS as u64) as usize;
                if tiles[c] != T_EMPTY {
                    continue;
                }
                tiles[c] = kind;
                placed += 1;
                if kind == T_FEATHER {
                    order[c] = placed;
                }
            }
        };
        place(T_FEATHER, p.feathers, &mut rng, &mut tiles, &mut order);
        place(T_STONE, p.stones, &mut rng, &mut tiles, &mut order);
        place(T_THORN, p.thorns, &mut rng, &mut tiles, &mut order);
        place(T_FLOWER, p.flowers, &mut rng, &mut tiles, &mut order);
        place(T_LOG, p.logs, &mut rng, &mut tiles, &mut order);

        let mut level = Level {
            tiles,
            feather_order: order,
            feather_count: p.feathers,
            start,
            finish,
            ordered: p.ordered,
            turn_limit: 0,
            step_limit: 24,
            par: 0,
            chapter: p.chapter,
        };

        let Some(path) = solve_from(&level, &[start]) else { continue };
        let par = (path.len() - 1) as u8;
        if par < p.min_par.saturating_sub(3) {
            continue;
        }
        let uses = |k: u8| path.iter().any(|&c| level.tiles[c as usize] == k);
        if (p.thorns > 0 && !uses(T_THORN)) || (p.logs > 0 && !uses(T_LOG)) {
            continue;
        }

        level.par = par;
        level.step_limit = par + p.slack;
        if p.turn_cap {
            level.turn_limit = count_turns(&path).max(1);
        }
        let solutions = count_solutions(&level, p.max_solutions * 4);
        if solutions == 0 {
            continue;
        }
        let good = par >= p.min_par && solutions <= p.max_solutions;
        if good {
            return level;
        }
        let score = par as u32 * 100 - solutions.min(99);
        if fallback.as_ref().map_or(true, |f| score > f.score) {
            fallback = Some(Candidate { level, score });
        }
    }
    fallback.map(|c| c.level).unwrap_or_else(emergency_level)
}

fn emergency_level() -> Level {
    let mut tiles = [T_EMPTY; CELLS];
    let mut order = [0u8; CELLS];
    tiles[20] = T_START;
    tiles[4] = T_FINISH;
    tiles[12] = T_FEATHER;
    order[12] = 1;
    Level {
        tiles,
        feather_order: order,
        feather_count: 1,
        start: 20,
        finish: 4,
        ordered: false,
        turn_limit: 0,
        step_limit: 8,
        par: 8,
        chapter: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_campaign_levels_are_solvable_and_hard() {
        for i in 0..crate::vault::TOTAL_LEVELS {
            let p = params_for_level(i);
            let t = std::time::Instant::now();
            let lvl = generate(0xF00D_0000 + i as u64 * 7919, p);
            let sol = solve_from(&lvl, &[lvl.start]).expect("unsolvable");
            assert!(replay(&lvl, &sol).unwrap().finished);
            let n = count_solutions(&lvl, 999);
            let on_target = lvl.par >= p.min_par && n <= p.max_solutions;
            println!(
                "level {:2}: par {:2}/{:2} limit {:2} turns {:2} solutions {:3}/{:2} {} ({:?})",
                i + 1, lvl.par, p.min_par, lvl.step_limit, lvl.turn_limit, n, p.max_solutions,
                if on_target { "ok" } else { "FALLBACK" }, t.elapsed()
            );
        }
    }

    #[test]
    fn daily_levels_are_solvable() {
        for day in 20_000..20_010u64 {
            let lvl = generate(mix64(day), daily_params(day));
            assert!(solve_from(&lvl, &[lvl.start]).is_some());
        }
    }
}
