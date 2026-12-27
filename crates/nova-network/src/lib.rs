pub fn received() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/net/dev").ok()?;
    text.lines()
        .filter_map(|s| {
            let (dev, row) = s.split_once(':')?;
            if dev.trim() == "lo" {
                return None;
            }
            row.split_whitespace().next()?.parse::<u64>().ok()
        })
        .reduce(u64::saturating_add)
}
pub fn rate(now: Option<u64>, then: Option<u64>, dt: f64) -> Option<f64> {
    Some(now?.checked_sub(then?)? as f64 / dt.max(0.001))
}
#[test]
fn reset() {
    assert_eq!(rate(Some(1), Some(9), 1.), None)
}
