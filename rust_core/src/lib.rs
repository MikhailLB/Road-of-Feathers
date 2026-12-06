pub mod engine;
pub mod progress;
pub mod vault;

use engine::*;
use progress::*;
use std::ffi::{c_char, CStr, CString};
use std::sync::Mutex;
use std::time::Instant;
use vault::*;

const DAILY_INDEX: i32 = -1;
const HINTS_EARLY: u8 = 2;
const HINTS_LATE: u8 = 1;
const STREAK_CAP: u32 = 10;
const HINT_PENALTY_PERCENT: u32 = 30;
const DAILY_STREAK_SCORE: u32 = 100;
const REMINDER_HOUR: i64 = 19;
const QUOTE_FIRST: u32 = 150;
const QUOTE_COUNT: u32 = 8;
const LEVEL_SEED_BASE: u64 = 0xF00D_0000;
const LEVEL_SEED_STEP: u64 = 7919;
const VERSION: &str = "1.0.0";

const JB_PATHS: [&str; 6] = [
    "/Applications/Cydia.app",
    "/Applications/Sileo.app",
    "/usr/sbin/sshd",
    "/etc/apt",
    "/private/var/lib/apt",
    "/var/jb",
];

struct Session {
    level: Level,
    seal: MaskedU64,
    index: i32,
    day: u64,
    path: Vec<u8>,
    walks: Vec<Walk>,
    path_seal: u64,
    hints_used: u8,
    hint_cell: i32,
    started: Instant,
    submitted: bool,
}

struct Core {
    progress: Progress,
    session: Option<Session>,
    save_ok: bool,
    session_ok: bool,
    device_ok: bool,
}

static CORE: Mutex<Option<Core>> = Mutex::new(None);

fn with_core<R>(f: impl FnOnce(&mut Core) -> R) -> R {
    let mut guard = CORE.lock().unwrap_or_else(|e| e.into_inner());
    let core = guard.get_or_insert_with(|| Core {
        progress: Progress::fresh(),
        session: None,
        save_ok: true,
        session_ok: true,
        device_ok: device_clean(),
    });
    f(core)
}

extern "C" {
    fn access(path: *const c_char, mode: i32) -> i32;
}

fn device_clean() -> bool {
    !JB_PATHS.iter().any(|p| {
        let c = CString::new(*p).unwrap_or_default();
        unsafe { access(c.as_ptr(), 0) == 0 }
    })
}

fn path_seal(path: &[u8]) -> u64 {
    path.iter()
        .fold(0x243F_6A88_85A3_08D3u64, |h, &c| mix64(h ^ c as u64).rotate_left(11))
}

fn level_seed(index: usize) -> u64 {
    LEVEL_SEED_BASE + index as u64 * LEVEL_SEED_STEP
}

fn hint_budget(chapter: u8) -> u8 {
    if chapter < 2 { HINTS_EARLY } else { HINTS_LATE }
}

fn t(core: &Core, id: u32) -> String {
    get_localized_string(id, core.progress.lang)
}

// ---------- JSON helpers ----------

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn arr<T: ToString>(items: impl Iterator<Item = T>) -> String {
    let v: Vec<String> = items.map(|i| i.to_string()).collect();
    format!("[{}]", v.join(","))
}

fn to_c(s: String) -> *mut c_char {
    CString::new(s.replace('\0', "")).unwrap_or_default().into_raw()
}

// ---------- Game logic ----------

impl Core {
    fn begin(&mut self, index: i32, day: u64) -> bool {
        let level = if index == DAILY_INDEX {
            if !self.progress.daily_available() {
                return false;
            }
            generate(mix64(day ^ 0xDA11_7EA1), daily_params(day))
        } else {
            let i = index as usize;
            if i >= TOTAL_LEVELS || !self.progress.is_unlocked(i) {
                return false;
            }
            generate(level_seed(i), params_for_level(i))
        };
        let seal = MaskedU64::new(level.checksum(), day ^ index as u64);
        let path = vec![level.start];
        self.session = Some(Session {
            walks: vec![Walk::new(&level)],
            path_seal: path_seal(&path),
            path,
            level,
            seal,
            index,
            day,
            hints_used: 0,
            hint_cell: -1,
            started: Instant::now(),
            submitted: false,
        });
        true
    }

    fn tap(&mut self, cell: u8) -> u32 {
        let Some(s) = self.session.as_mut() else { return R_INTEGRITY };
        if s.submitted {
            return R_BLOCKED;
        }
        if let Some(pos) = s.path.iter().position(|&c| c == cell) {
            s.path.truncate(pos + 1);
            s.walks.truncate(pos + 1);
            s.path_seal = path_seal(&s.path);
            s.hint_cell = -1;
            return 0;
        }
        let last = *s.walks.last().expect("walk");
        match try_step(&s.level, &last, cell) {
            Ok(w) => {
                s.path.push(cell);
                s.walks.push(w);
                s.path_seal = path_seal(&s.path);
                s.hint_cell = -1;
                0
            }
            Err(r) => r,
        }
    }

    fn undo(&mut self) {
        if let Some(s) = self.session.as_mut() {
            if s.path.len() > 1 && !s.submitted {
                s.path.pop();
                s.walks.pop();
                s.path_seal = path_seal(&s.path);
                s.hint_cell = -1;
            }
        }
    }

    fn clear(&mut self) {
        if let Some(s) = self.session.as_mut() {
            if !s.submitted {
                s.path.truncate(1);
                s.walks.truncate(1);
                s.path_seal = path_seal(&s.path);
                s.hint_cell = -1;
            }
        }
    }

    /// Returns 0 with hint_cell set, or a text id explaining why no hint is given.
    fn hint(&mut self) -> u32 {
        let Some(s) = self.session.as_mut() else { return R_INTEGRITY };
        if s.hints_used >= hint_budget(s.level.chapter) {
            return 329;
        }
        match solve_from(&s.level, &s.path) {
            Some(full) if full.len() > s.path.len() => {
                s.hints_used += 1;
                s.hint_cell = full[s.path.len()] as i32;
                0
            }
            _ => 66,
        }
    }

    fn verify_session(&self, s: &Session) -> Result<Walk, u32> {
        if !s.seal.verify() || s.seal.get() != s.level.checksum() {
            return Err(R_INTEGRITY);
        }
        if s.path_seal != path_seal(&s.path) || s.path.len() != s.walks.len() {
            return Err(R_INTEGRITY);
        }
        let w = replay(&s.level, &s.path)?;
        if !self.progress.intact() {
            return Err(R_INTEGRITY);
        }
        let min_ms = w.steps as u128 * MIN_PLAUSIBLE_STEP_MS as u128;
        if s.started.elapsed().as_millis() < min_ms {
            return Err(R_TIMING);
        }
        Ok(w)
    }

    fn submit(&mut self) -> String {
        let Some(s) = self.session.take() else {
            return format!("{{\"success\":false,\"reason\":{}}}", esc(&t(self, R_INTEGRITY)));
        };
        let verdict = self.verify_session(&s);
        let w = match verdict {
            Ok(w) if w.finished => w,
            Ok(_) => {
                let reason = t(self, R_NO_FINISH);
                self.session = Some(s);
                return format!("{{\"success\":false,\"reason\":{}}}", esc(&reason));
            }
            Err(r) => {
                if r == R_INTEGRITY || r == R_TIMING {
                    self.session_ok = false;
                }
                let reason = t(self, r);
                self.session = Some(s);
                return format!("{{\"success\":false,\"reason\":{}}}", esc(&reason));
            }
        };

        let lvl = &s.level;
        let perfect = w.steps <= lvl.par;
        let mut stars: u8 = if perfect { 3 } else if w.steps <= lvl.par + 2 { 2 } else { 1 };
        if s.hints_used == 1 {
            stars = stars.min(2);
        } else if s.hints_used >= 2 {
            stars = 1;
        }

        let streak = (self.progress.win_streak.get() + 1).min(STREAK_CAP);
        let spare = w.steps_allowed(lvl).saturating_sub(w.steps) as u32;
        let mut score = BASE_LEVEL_SCORE
            + lvl.feather_count as u32 * FEATHER_BONUS_SCORE
            + spare * SPARE_STEP_SCORE
            + if perfect { PAR_BONUS_SCORE } else { 0 }
            + streak * STREAK_MULTIPLIER_STEP;
        score = score * (100 - (HINT_PENALTY_PERCENT * s.hints_used as u32).min(90)) / 100;

        let stars_before = self.progress.total_stars();
        let p = &mut self.progress;
        let mut daily_bonus = 0;
        if s.index == DAILY_INDEX {
            if p.daily_last != s.day {
                p.daily_streak = if p.daily_last + 1 == s.day { p.daily_streak + 1 } else { 1 };
                p.daily_last = s.day;
                daily_bonus = DAILY_BONUS_SCORE + p.daily_streak * DAILY_STREAK_SCORE;
                score += daily_bonus;
            } else {
                score = 0;
            }
        } else {
            let i = s.index as usize;
            p.stars[i] = p.stars[i].max(stars);
            p.best[i] = p.best[i].max(score);
        }
        p.win_streak.set(streak);
        p.total_score.set(p.total_score.get() + score as u64);
        p.feathers.set(p.feathers.get() + lvl.feather_count as u32);
        p.reseal();

        let stars_after = self.progress.total_stars();
        let unlocked: Vec<String> = (0..CELLAR_SIZE)
            .filter(|&i| CELLAR_STARS[i] > stars_before && CELLAR_STARS[i] <= stars_after)
            .map(|i| t(self, 200 + i as u32))
            .collect();
        let has_next = s.index >= 0 && (s.index as usize + 1) < TOTAL_LEVELS;

        format!(
            "{{\"success\":true,\"reason\":{},\"score\":{},\"stars\":{},\"feathers\":{},\"steps\":{},\"par\":{},\"perfect\":{},\"dailyBonus\":{},\"unlocked\":{},\"hasNext\":{},\"nextIndex\":{},\"totalScore\":{}}}",
            esc(&if perfect { t(self, 310) } else { t(self, 47) }),
            score,
            stars,
            lvl.feather_count,
            w.steps,
            lvl.par,
            perfect,
            daily_bonus,
            arr(unlocked.iter().map(|u| esc(u))),
            has_next,
            if has_next { s.index + 1 } else { -1 },
            self.progress.total_score.get()
        )
    }

    fn board_json(&self) -> String {
        let Some(s) = self.session.as_ref() else { return "{}".into() };
        let w = s.walks.last().expect("walk");
        let lvl = &s.level;
        let title = if s.index == DAILY_INDEX {
            t(self, 93)
        } else {
            format!("{} {}", t(self, 40), s.index + 1)
        };
        let quote_id = QUOTE_FIRST + (mix64(s.index as u64 ^ s.day) % QUOTE_COUNT as u64) as u32;
        format!(
            "{{\"index\":{},\"daily\":{},\"title\":{},\"chapter\":{},\"chapterName\":{},\"tiles\":{},\"order\":{},\"path\":{},\"collected\":{},\"featherCount\":{},\"shields\":{},\"steps\":{},\"stepLimit\":{},\"par\":{},\"turns\":{},\"turnLimit\":{},\"ordered\":{},\"finished\":{},\"hintsLeft\":{},\"hintCell\":{},\"trail\":{},\"quote\":{}}}",
            s.index,
            s.index == DAILY_INDEX,
            esc(&title),
            lvl.chapter,
            esc(&t(self, 70 + lvl.chapter as u32 * 2)),
            arr(lvl.tiles.iter()),
            arr(lvl.feather_order.iter()),
            arr(s.path.iter()),
            w.collected,
            lvl.feather_count,
            w.shields,
            w.steps,
            w.steps_allowed(lvl),
            lvl.par,
            w.turns,
            lvl.turn_limit,
            lvl.ordered,
            w.finished,
            hint_budget(lvl.chapter).saturating_sub(s.hints_used),
            s.hint_cell,
            esc(TRAIL_COLORS[self.progress.equipped as usize % TRAIL_COLORS.len()]),
            esc(&t(self, quote_id))
        )
    }

    fn overview_json(&self, day: u64) -> String {
        let p = &self.progress;
        let levels = arr((0..TOTAL_LEVELS).map(|i| {
            format!(
                "{{\"index\":{},\"stars\":{},\"unlocked\":{},\"best\":{}}}",
                i,
                p.stars[i],
                p.is_unlocked(i),
                p.best[i]
            )
        }));
        let chapters = arr((0..CHAPTER_COUNT as u32).map(|c| {
            let first = c as usize * LEVELS_PER_CHAPTER;
            format!(
                "{{\"name\":{},\"desc\":{},\"first\":{},\"count\":{},\"unlocked\":{}}}",
                esc(&t(self, 70 + c * 2)),
                esc(&t(self, 71 + c * 2)),
                first,
                LEVELS_PER_CHAPTER,
                p.is_unlocked(first)
            )
        }));
        let cellar = arr((0..CELLAR_SIZE).map(|i| {
            format!(
                "{{\"index\":{},\"name\":{},\"sub\":{},\"desc\":{},\"needed\":{},\"unlocked\":{},\"equipped\":{},\"spirit\":{},\"color\":{},\"trail\":{}}}",
                i,
                esc(&t(self, 200 + i as u32)),
                esc(&t(self, 220 + i as u32)),
                esc(&t(self, 240 + i as u32)),
                CELLAR_STARS[i],
                p.cellar_unlocked(i),
                p.equipped as usize == i,
                i < CELLAR_SIZE / 2,
                esc(TRAIL_COLORS[i % TRAIL_COLORS.len()]),
                esc(&t(self, 260 + (i % TRAIL_COLORS.len()) as u32))
            )
        }));
        format!(
            "{{\"levels\":{},\"chapters\":{},\"cellar\":{},\"totalStars\":{},\"maxStars\":{},\"totalScore\":{},\"feathers\":{},\"cleared\":{},\"rank\":{},\"streak\":{},\"dailyAvailable\":{},\"dailyDone\":{},\"dailyStreak\":{},\"dailySeed\":{},\"dailyUnlockNeed\":{},\"integrity\":{{\"device\":{},\"save\":{},\"session\":{}}},\"version\":{}}}",
            levels,
            chapters,
            cellar,
            p.total_stars(),
            TOTAL_LEVELS * 3,
            p.total_score.get(),
            p.feathers.get(),
            p.cleared(),
            esc(&t(self, 140 + p.rank_index() as u32)),
            p.win_streak.get(),
            p.daily_available(),
            p.daily_last == day,
            p.daily_streak,
            esc(&format!("{:08X}", mix64(day ^ 0xDA11_7EA1) as u32)),
            DAILY_UNLOCK_CLEARED,
            self.device_ok,
            self.save_ok,
            self.session_ok && p.intact(),
            esc(VERSION)
        )
    }
}

// ---------- C ABI ----------

/// Loads a signed save blob. Returns 0 = fresh start, 1 = loaded, 2 = tampered save discarded.
#[no_mangle]
pub extern "C" fn rof_init(blob: *const c_char) -> i32 {
    let text = if blob.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(blob) }.to_string_lossy().into_owned()
    };
    with_core(|core| {
        core.session = None;
        if text.is_empty() {
            core.progress = Progress::fresh();
            return 0;
        }
        match Progress::import(&text) {
            Some(p) => {
                core.progress = p;
                1
            }
            None => {
                core.progress = Progress::fresh();
                core.save_ok = false;
                2
            }
        }
    })
}

#[no_mangle]
pub extern "C" fn rof_export_save() -> *mut c_char {
    to_c(with_core(|c| c.progress.export()))
}

#[no_mangle]
pub extern "C" fn rof_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)) };
    }
}

#[no_mangle]
pub extern "C" fn rof_text(id: u32) -> *mut c_char {
    to_c(with_core(|c| t(c, id)))
}

#[no_mangle]
pub extern "C" fn rof_link(id: u32) -> *mut c_char {
    to_c(get_secret_string(id))
}

/// Integer constants consumed by the UI layer.
#[no_mangle]
pub extern "C" fn rof_const(id: u32) -> i64 {
    match id {
        1 => GRID_SIZE as i64,
        2 => TOTAL_LEVELS as i64,
        3 => CURRENT_MIN_BIRTH_YEAR as i64,
        4 => MIN_LEGAL_AGE as i64,
        5 => REMINDER_HOUR,
        6 => LEVELS_PER_CHAPTER as i64,
        7 => CHAPTER_COUNT as i64,
        _ => 0,
    }
}

/// Normalized geometry of the 5x5 board artwork. axis 0 = x centers, 1 = y centers, 2 = cell size.
#[no_mangle]
pub extern "C" fn rof_geometry(axis: u32, index: u32) -> f64 {
    let i = (index as usize).min(GRID_SIZE - 1);
    match axis {
        0 => CELL_X_CENTERS[i],
        1 => CELL_Y_CENTERS[i],
        _ => CELL_NORM_SIZE,
    }
}

/// Settings: 1 language, 2 sound, 3 haptics, 4 reminders, 5 notification prompt shown, 6 equipped cellar item.
#[no_mangle]
pub extern "C" fn rof_get(key: u32) -> i32 {
    with_core(|c| {
        let p = &c.progress;
        match key {
            1 => p.lang as i32,
            2 => p.sound as i32,
            3 => p.haptics as i32,
            4 => p.reminders as i32,
            5 => p.notif_prompted as i32,
            6 => p.equipped as i32,
            _ => 0,
        }
    })
}

#[no_mangle]
pub extern "C" fn rof_set(key: u32, value: i32) -> i32 {
    with_core(|c| {
        let p = &mut c.progress;
        match key {
            1 => p.lang = value.clamp(0, 3) as u8,
            2 => p.sound = value != 0,
            3 => p.haptics = value != 0,
            4 => p.reminders = value != 0,
            5 => p.notif_prompted = value != 0,
            6 => {
                let i = value.clamp(0, CELLAR_SIZE as i32 - 1) as usize;
                if !p.cellar_unlocked(i) {
                    return 0;
                }
                p.equipped = i as u8;
            }
            _ => return 0,
        }
        p.reseal();
        1
    })
}

#[no_mangle]
pub extern "C" fn rof_age_verified() -> i32 {
    with_core(|c| (c.progress.birth_year != 0) as i32)
}

/// Returns 1 if the user is 18+ (age computed conservatively from birth year), else 0.
#[no_mangle]
pub extern "C" fn rof_age_submit(birth_year: u32, current_year: u32) -> i32 {
    if birth_year < CURRENT_MIN_BIRTH_YEAR || birth_year > current_year {
        return 0;
    }
    let age_at_worst = current_year - birth_year - 1;
    if age_at_worst < MIN_LEGAL_AGE {
        return 0;
    }
    with_core(|c| {
        c.progress.birth_year = birth_year;
        1
    })
}

#[no_mangle]
pub extern "C" fn rof_reset_progress() {
    with_core(|c| {
        let lang = c.progress.lang;
        let birth = c.progress.birth_year;
        c.progress = Progress::fresh();
        c.progress.lang = lang;
        c.progress.birth_year = birth;
        c.progress.notif_prompted = true;
        c.session = None;
        c.save_ok = true;
        c.session_ok = true;
    })
}

/// index -1 starts the daily trail for `day` (days since Unix epoch).
#[no_mangle]
pub extern "C" fn rof_level_begin(index: i32, day: u64) -> i32 {
    with_core(|c| c.begin(index, day) as i32)
}

/// Extends the route to `cell` (or truncates back to it). Returns 0 or a reason text id.
#[no_mangle]
pub extern "C" fn rof_tap(cell: u32) -> u32 {
    with_core(|c| c.tap(cell.min(255) as u8))
}

#[no_mangle]
pub extern "C" fn rof_undo() {
    with_core(|c| c.undo())
}

#[no_mangle]
pub extern "C" fn rof_clear() {
    with_core(|c| c.clear())
}

#[no_mangle]
pub extern "C" fn rof_hint() -> u32 {
    with_core(|c| c.hint())
}

#[no_mangle]
pub extern "C" fn rof_board_json() -> *mut c_char {
    to_c(with_core(|c| c.board_json()))
}

#[no_mangle]
pub extern "C" fn rof_submit_json() -> *mut c_char {
    to_c(with_core(|c| c.submit()))
}

#[no_mangle]
pub extern "C" fn rof_overview_json(day: u64) -> *mut c_char {
    to_c(with_core(|c| c.overview_json(day)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_and_links_decrypt() {
        assert_eq!(get_localized_string(3, 0), "PLAY");
        assert_eq!(get_localized_string(3, 3), "JOGAR");
        assert_eq!(get_secret_string(SECRET_ID_PRIVACY_URL), "https://roadoffeathers.com/privacy-policy.html");
        assert_eq!(get_secret_string(SECRET_ID_SUPPORT_URL), "https://roadoffeathers.com/support.html");
    }

    #[test]
    fn full_level_flow_with_solver_route() {
        let mut core = Core {
            progress: Progress::fresh(),
            session: None,
            save_ok: true,
            session_ok: true,
            device_ok: true,
        };
        assert!(core.begin(0, 20_000));
        let s = core.session.as_ref().unwrap();
        let route = solve_from(&s.level, &s.path).unwrap();
        for &cell in &route[1..] {
            assert_eq!(core.tap(cell), 0);
        }
        core.session.as_mut().unwrap().started = Instant::now() - std::time::Duration::from_secs(5);
        let res = core.submit();
        assert!(res.contains("\"success\":true"), "{res}");
        assert_eq!(core.progress.stars[0], 3);
        assert!(core.progress.is_unlocked(1));
    }

    #[test]
    fn speedhack_is_rejected() {
        let mut core = Core {
            progress: Progress::fresh(),
            session: None,
            save_ok: true,
            session_ok: true,
            device_ok: true,
        };
        core.begin(0, 1);
        let s = core.session.as_ref().unwrap();
        let route = solve_from(&s.level, &s.path).unwrap();
        for &cell in &route[1..] {
            core.tap(cell);
        }
        let res = core.submit();
        assert!(res.contains("\"success\":false"));
        assert!(!core.session_ok);
    }
}
