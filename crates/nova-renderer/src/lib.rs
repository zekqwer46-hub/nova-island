pub fn format_time(t: u64) -> String {
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
pub fn mode(open: bool, notice: bool, activities: usize) -> &'static str {
    match (open, notice, activities) {
        (true, _, _) => "expanded",
        (_, true, _) => "notification",
        (_, _, 0) => "idle",
        (_, _, 1) => "compact",
        _ => "split",
    }
}
#[test]
fn states() {
    assert_eq!(mode(false, false, 2), "split");
    assert_eq!(format_time(3661), "1:01:01")
}
