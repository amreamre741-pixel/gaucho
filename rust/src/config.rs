/*=====================
 * Twin City Legends - Server Configuration
 * Customized for youcefdz
 =====================*/

pub const DEFAULT_SERVER_NAME: &str = "Twin City Legends";
pub const DEFAULT_GM_LIST: &str = "youcefdz";
pub const DEFAULT_ADMIN_KEY: &str = "youcefdz2026";

/// Safe maps where Player-vs-Player (PK) is disabled:
/// 1002 = Twin City, 1036 = Market, 1010 = Birth Village, 1039 = Training Grounds, 6000 = Jail
pub const SAFE_MAPS: [u32; 5] = [1002, 1036, 1010, 1039, 6000];

pub fn server_name() -> String {
    std::env::var("TCL_SERVER_NAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SERVER_NAME.to_string())
}

pub fn exp_rate() -> u64 {
    std::env::var("TCL_EXP_RATE")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(10)
}

pub fn gold_rate() -> u32 {
    std::env::var("TCL_GOLD_RATE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(5)
}

pub fn meteor_chance() -> f64 {
    std::env::var("TCL_METEOR_CHANCE")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v.clamp(0.0, 1.0))
        .unwrap_or(0.04)
}

pub fn db_chance() -> f64 {
    std::env::var("TCL_DB_CHANCE")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v.clamp(0.0, 1.0))
        .unwrap_or(0.005)
}

pub fn admin_key() -> String {
    std::env::var("TCL_ADMIN_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_ADMIN_KEY.to_string())
}

pub fn is_gm(hero_name: &str, account: Option<&str>) -> bool {
    let raw = std::env::var("CQ2_GM").unwrap_or_else(|_| DEFAULT_GM_LIST.to_string());
    raw.split(',').map(str::trim).filter(|s| !s.is_empty()).any(|gm| {
        gm.eq_ignore_ascii_case(hero_name)
            || account.is_some_and(|a| gm.eq_ignore_ascii_case(a))
    })
}

pub fn is_safe_map(map: u32) -> bool {
    SAFE_MAPS.contains(&map)
}
