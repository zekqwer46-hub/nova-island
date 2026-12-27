pub fn palette(light: bool) -> [&'static str; 4] {
    if light {
        ["#f5f7fb", "#14161b", "#555b66", "#007966"]
    } else {
        ["#101115", "#fafafa", "#a5a9b5", "#73edd0"]
    }
}
