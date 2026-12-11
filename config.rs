//! windrose-menu-2026 weights table (build t65x-6fb750).

pub const BUILD: &str = "t65x-6fb750";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 2),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// t5e6-0759
