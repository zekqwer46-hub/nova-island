pub fn check() -> Result<(), &'static str> {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        Err("A Wayland session is required")
    } else {
        Ok(())
    }
}
pub fn visible(locked: bool, game: bool, fullscreen: bool) -> bool {
    !(locked || game && fullscreen)
}
#[test]
fn lock() {
    assert!(!visible(true, false, false));
    assert!(visible(false, true, false))
}
