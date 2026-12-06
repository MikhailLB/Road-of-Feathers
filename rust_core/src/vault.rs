include!(concat!(env!("OUT_DIR"), "/obfuscated_strings.rs"));

const MASTER_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

pub const GRID_SIZE: usize = 5;
pub const TOTAL_LEVELS: usize = 60;
pub const CHAPTER_COUNT: usize = 6;
pub const LEVELS_PER_CHAPTER: usize = 10;
pub const MIN_LEGAL_AGE: u32 = 18;
pub const CURRENT_MIN_BIRTH_YEAR: u32 = 1920;
pub const BASE_LEVEL_SCORE: u32 = 1000;
pub const FEATHER_BONUS_SCORE: u32 = 250;
pub const PAR_BONUS_SCORE: u32 = 500;
pub const SPARE_STEP_SCORE: u32 = 120;
pub const STREAK_MULTIPLIER_STEP: u32 = 150;
pub const MIN_PLAUSIBLE_STEP_MS: u64 = 50;
pub const DAILY_BONUS_SCORE: u32 = 1500;

pub const CELL_X_CENTERS: [f64; 5] = [0.1368, 0.3206, 0.5020, 0.6822, 0.8656];
pub const CELL_Y_CENTERS: [f64; 5] = [0.1415, 0.3293, 0.5120, 0.6906, 0.8684];
pub const CELL_NORM_SIZE: f64 = 0.1740;

pub const SECRET_ID_PRIVACY_URL: u32 = 1;
pub const SECRET_ID_SUPPORT_URL: u32 = 2;
pub const SECRET_ID_APP_STORE_URL: u32 = 3;
pub const SECRET_ID_APPLE_ID: u32 = 4;
pub const SECRET_ID_BUNDLE_ID: u32 = 5;

#[inline]
pub fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn decrypt_bytes(input: &[u8], salt: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut state = mix64(MASTER_SEED ^ salt ^ ((input.len() as u64).wrapping_mul(0x517C_C1B7)));
    for (idx, &enc) in input.iter().enumerate() {
        state = mix64(state.wrapping_add((idx as u64).wrapping_mul(0x9E37_79B9) ^ 0xA5A5_5A5A));
        let k = (state & 0xFF) as u8;
        let rot = ((state >> 8) & 7) as u32;
        let unxored = enc ^ ((state >> 16) as u8);
        let unrot = unxored.rotate_right(rot);
        let plain = unrot.wrapping_sub(((idx as u8).wrapping_mul(17)) ^ k);
        out.push(plain);
    }
    out
}

pub fn decrypt_string(bytes: &[u8], salt: u64) -> String {
    let plain = decrypt_bytes(bytes, salt);
    String::from_utf8(plain).unwrap_or_default()
}

pub fn get_localized_string(id: u32, lang: u8) -> String {
    let target_lang = if lang <= 3 { lang } else { 0 };
    if let Some(entry) = LOCALIZED_TABLE
        .iter()
        .find(|e| e.id == id && e.lang == target_lang)
    {
        return decrypt_string(entry.bytes, entry.salt);
    }
    if let Some(entry) = LOCALIZED_TABLE.iter().find(|e| e.id == id && e.lang == 0) {
        return decrypt_string(entry.bytes, entry.salt);
    }
    String::new()
}

pub fn get_secret_string(secret_id: u32) -> String {
    match secret_id {
        SECRET_ID_PRIVACY_URL => decrypt_string(SECRET_PRIVACY_URL_BYTES, SECRET_PRIVACY_URL_SALT),
        SECRET_ID_SUPPORT_URL => decrypt_string(SECRET_SUPPORT_URL_BYTES, SECRET_SUPPORT_URL_SALT),
        SECRET_ID_APP_STORE_URL => decrypt_string(SECRET_APP_STORE_URL_BYTES, SECRET_APP_STORE_URL_SALT),
        SECRET_ID_APPLE_ID => decrypt_string(SECRET_APPLE_ID_BYTES, SECRET_APPLE_ID_SALT),
        SECRET_ID_BUNDLE_ID => decrypt_string(SECRET_BUNDLE_ID_BYTES, SECRET_BUNDLE_ID_SALT),
        _ => String::new(),
    }
}

pub fn get_hmac_pepper() -> Vec<u8> {
    decrypt_bytes(SECRET_HMAC_PEPPER_BYTES, SECRET_HMAC_PEPPER_SALT)
}

#[derive(Clone, Debug)]
pub struct MaskedU32 {
    masked: u32,
    mask: u32,
    shadow_checksum: u32,
}

impl MaskedU32 {
    pub fn new(value: u32, seed: u64) -> Self {
        let mask = (mix64(seed) & 0xFFFF_FFFF) as u32 ^ 0xA3C5_9E17;
        let masked = value ^ mask;
        let shadow_checksum = Self::compute_check(value, mask);
        Self { masked, mask, shadow_checksum }
    }

    #[inline]
    fn compute_check(value: u32, mask: u32) -> u32 {
        value.rotate_left(13).wrapping_add(mask.rotate_right(7)) ^ 0x5B9D_31F7
    }

    pub fn get(&self) -> u32 {
        self.masked ^ self.mask
    }

    pub fn verify(&self) -> bool {
        Self::compute_check(self.get(), self.mask) == self.shadow_checksum
    }

    pub fn set(&mut self, value: u32) {
        let new_mask = (mix64((self.mask as u64).wrapping_add(value as u64).wrapping_add(0x9E37_79B9))
            & 0xFFFF_FFFF) as u32
            ^ 0x71E3_4D29;
        self.mask = new_mask;
        self.masked = value ^ new_mask;
        self.shadow_checksum = Self::compute_check(value, new_mask);
    }
}

#[derive(Clone, Debug)]
pub struct MaskedU64 {
    masked: u64,
    mask: u64,
    shadow_checksum: u64,
}

impl MaskedU64 {
    pub fn new(value: u64, seed: u64) -> Self {
        let mask = mix64(seed ^ 0xD1B5_4A32_D192_ED03);
        let masked = value ^ mask;
        let shadow_checksum = Self::compute_check(value, mask);
        Self { masked, mask, shadow_checksum }
    }

    #[inline]
    fn compute_check(value: u64, mask: u64) -> u64 {
        mix64(value ^ mask.rotate_left(19) ^ 0xF1EA_5EED_CAFE_BEEF)
    }

    pub fn get(&self) -> u64 {
        self.masked ^ self.mask
    }

    pub fn verify(&self) -> bool {
        Self::compute_check(self.get(), self.mask) == self.shadow_checksum
    }

    pub fn set(&mut self, value: u64) {
        let new_mask = mix64(self.mask.wrapping_add(value).wrapping_add(0x9E37_79B9_7F4A_7C15));
        self.mask = new_mask;
        self.masked = value ^ new_mask;
        self.shadow_checksum = Self::compute_check(value, new_mask);
    }
}
