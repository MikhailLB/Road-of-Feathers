use crate::vault::{get_hmac_pepper, mix64, MaskedU32, MaskedU64, TOTAL_LEVELS};

pub const CELLAR_SIZE: usize = 12;
pub const CELLAR_STARS: [u32; CELLAR_SIZE] = [0, 4, 8, 12, 18, 24, 30, 36, 44, 52, 60, 68];
pub const TRAIL_COLORS: [&str; 6] = ["FFD54A", "E8892B", "C8693A", "D2352B", "DDE7F0", "4CC38A"];
pub const RANK_STARS: [u32; 6] = [0, 10, 22, 36, 50, 64];
pub const DAILY_UNLOCK_CLEARED: u32 = 3;

const SAVE_TAG: &str = "R1";

pub struct Progress {
    pub stars: [u8; TOTAL_LEVELS],
    pub best: [u32; TOTAL_LEVELS],
    pub total_score: MaskedU64,
    pub feathers: MaskedU32,
    pub win_streak: MaskedU32,
    pub daily_last: u64,
    pub daily_streak: u32,
    pub equipped: u8,
    pub lang: u8,
    pub sound: bool,
    pub haptics: bool,
    pub reminders: bool,
    pub birth_year: u32,
    pub notif_prompted: bool,
    table_check: u64,
}

impl Progress {
    pub fn fresh() -> Self {
        let mut p = Self {
            stars: [0; TOTAL_LEVELS],
            best: [0; TOTAL_LEVELS],
            total_score: MaskedU64::new(0, 0x51),
            feathers: MaskedU32::new(0, 0x52),
            win_streak: MaskedU32::new(0, 0x53),
            daily_last: 0,
            daily_streak: 0,
            equipped: 0,
            lang: 0,
            sound: true,
            haptics: true,
            reminders: false,
            birth_year: 0,
            notif_prompted: false,
            table_check: 0,
        };
        p.reseal();
        p
    }

    fn compute_table_check(&self) -> u64 {
        let mut h = 0xA076_1D64_78BD_642Fu64;
        for i in 0..TOTAL_LEVELS {
            h = mix64(h ^ (self.stars[i] as u64) << 40 ^ self.best[i] as u64 ^ (i as u64) << 56);
        }
        mix64(h ^ self.daily_last ^ (self.daily_streak as u64) << 32 ^ self.equipped as u64)
    }

    pub fn reseal(&mut self) {
        self.table_check = self.compute_table_check();
    }

    pub fn intact(&self) -> bool {
        self.table_check == self.compute_table_check()
            && self.total_score.verify()
            && self.feathers.verify()
            && self.win_streak.verify()
    }

    pub fn total_stars(&self) -> u32 {
        self.stars.iter().map(|&s| s as u32).sum()
    }

    pub fn cleared(&self) -> u32 {
        self.stars.iter().filter(|&&s| s > 0).count() as u32
    }

    pub fn is_unlocked(&self, index: usize) -> bool {
        index == 0 || (index < TOTAL_LEVELS && self.stars[index - 1] > 0)
    }

    pub fn rank_index(&self) -> usize {
        let stars = self.total_stars();
        RANK_STARS.iter().rposition(|&need| stars >= need).unwrap_or(0)
    }

    pub fn cellar_unlocked(&self, item: usize) -> bool {
        item < CELLAR_SIZE && self.total_stars() >= CELLAR_STARS[item]
    }

    pub fn daily_available(&self) -> bool {
        self.cleared() >= DAILY_UNLOCK_CLEARED
    }

    fn serialize_plain(&self) -> String {
        let stars: String = self.stars.iter().map(|s| char::from(b'0' + s)).collect();
        let best: Vec<String> = self.best.iter().map(|b| b.to_string()).collect();
        format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{}",
            stars,
            best.join(","),
            self.total_score.get(),
            self.feathers.get(),
            self.win_streak.get(),
            self.daily_last,
            self.daily_streak,
            self.equipped,
            self.lang,
            self.sound as u8,
            self.haptics as u8,
            self.reminders as u8,
            self.birth_year,
            self.notif_prompted as u8
        )
    }

    pub fn export(&self) -> String {
        let plain = self.serialize_plain();
        let pepper = get_hmac_pepper();
        let nonce = mix64(self.total_score.get() ^ self.daily_last ^ plain.len() as u64);
        let cipher = keystream_xor(plain.as_bytes(), &pepper, nonce);
        let sig = sign(&cipher, &pepper, nonce);
        format!("{SAVE_TAG}.{nonce:016x}.{}.{sig:016x}", to_hex(&cipher))
    }

    /// Returns None when the blob is malformed or its signature does not match.
    pub fn import(blob: &str) -> Option<Self> {
        let parts: Vec<&str> = blob.trim().split('.').collect();
        if parts.len() != 4 || parts[0] != SAVE_TAG {
            return None;
        }
        let nonce = u64::from_str_radix(parts[1], 16).ok()?;
        let cipher = from_hex(parts[2])?;
        let sig = u64::from_str_radix(parts[3], 16).ok()?;
        let pepper = get_hmac_pepper();
        if sign(&cipher, &pepper, nonce) != sig {
            return None;
        }
        let plain = String::from_utf8(keystream_xor(&cipher, &pepper, nonce)).ok()?;
        let f: Vec<&str> = plain.split(';').collect();
        if f.len() != 14 || f[0].len() != TOTAL_LEVELS {
            return None;
        }
        let mut p = Self::fresh();
        for (i, c) in f[0].bytes().enumerate() {
            let s = c.checked_sub(b'0')?;
            if s > 3 {
                return None;
            }
            p.stars[i] = s;
        }
        let best: Vec<&str> = f[1].split(',').collect();
        if best.len() != TOTAL_LEVELS {
            return None;
        }
        for (i, b) in best.iter().enumerate() {
            p.best[i] = b.parse().ok()?;
        }
        p.total_score.set(f[2].parse().ok()?);
        p.feathers.set(f[3].parse().ok()?);
        p.win_streak.set(f[4].parse().ok()?);
        p.daily_last = f[5].parse().ok()?;
        p.daily_streak = f[6].parse().ok()?;
        p.equipped = f[7].parse::<u8>().ok()?.min(CELLAR_SIZE as u8 - 1);
        p.lang = f[8].parse::<u8>().ok()?.min(3);
        p.sound = f[9] == "1";
        p.haptics = f[10] == "1";
        p.reminders = f[11] == "1";
        p.birth_year = f[12].parse().ok()?;
        p.notif_prompted = f[13] == "1";
        for i in 1..TOTAL_LEVELS {
            if p.stars[i] > 0 && p.stars[i - 1] == 0 {
                return None;
            }
        }
        p.reseal();
        Some(p)
    }
}

fn keystream_xor(data: &[u8], pepper: &[u8], nonce: u64) -> Vec<u8> {
    let mut state = nonce;
    for &b in pepper {
        state = mix64(state ^ b as u64);
    }
    data.iter()
        .enumerate()
        .map(|(i, &b)| {
            state = mix64(state.wrapping_add(i as u64 ^ 0x2545_F491_4F6C_DD1D));
            b ^ (state >> 24) as u8
        })
        .collect()
}

fn sign(data: &[u8], pepper: &[u8], nonce: u64) -> u64 {
    let mut h = mix64(nonce ^ 0x5851_F42D_4C95_7F2D);
    for &b in pepper.iter().chain(data.iter()).chain(pepper.iter()) {
        h = mix64(h ^ b as u64).rotate_left(17);
    }
    mix64(h ^ data.len() as u64)
}

fn to_hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_roundtrip_and_tamper_detection() {
        let mut p = Progress::fresh();
        p.stars[0] = 3;
        p.stars[1] = 2;
        p.best[0] = 2450;
        p.total_score.set(9999);
        p.lang = 2;
        p.birth_year = 1990;
        p.reseal();
        let blob = p.export();
        let back = Progress::import(&blob).expect("roundtrip");
        assert_eq!(back.stars[0], 3);
        assert_eq!(back.total_score.get(), 9999);
        assert_eq!(back.lang, 2);

        let mut bytes = blob.into_bytes();
        let idx = 25;
        bytes[idx] = if bytes[idx] == b'a' { b'b' } else { b'a' };
        assert!(Progress::import(&String::from_utf8(bytes).unwrap()).is_none());
    }
}
