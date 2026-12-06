//! Prints a signed save blob for simulator testing: `cargo run --example dev_save -- <cleared_levels> <lang>`.
use road_of_feathers_core::progress::Progress;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cleared: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let lang: u8 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
    let mut p = Progress::fresh();
    for i in 0..cleared.min(road_of_feathers_core::vault::TOTAL_LEVELS) {
        p.stars[i] = 3 - (i % 2) as u8;
        p.best[i] = 2500;
    }
    p.total_score.set(cleared as u64 * 2500);
    p.feathers.set(cleared as u32 * 3);
    p.lang = lang;
    p.birth_year = 1990;
    p.reseal();
    println!("{}", p.export());
}
