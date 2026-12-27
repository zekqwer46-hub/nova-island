#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct Spring {
    pub x: f64,
    pub v: f64,
}
impl Spring {
    pub fn tick(&mut self, target: f64, seconds: f64) -> bool {
        let t = seconds.clamp(0., 0.3);
        let y = self.x - target;
        let b = (self.v + 22. * y) / 13.;
        let (s, c) = (13. * t).sin_cos();
        let e = (-22. * t).exp();
        self.x = target + e * (y * c + b * s);
        self.v = e * ((13. * b - 22. * y) * c - (13. * y + 22. * b) * s);
        if (self.x - target).abs() < 0.01 && self.v.abs() < 0.15 {
            self.x = target;
            self.v = 0.;
            false
        } else {
            true
        }
    }
}
#[test]
fn refresh() {
    let mut a = Spring::default();
    let mut b = a;
    for _ in 0..10 {
        a.tick(1., 1. / 60.);
        b.tick(1., 1. / 120.);
        b.tick(1., 1. / 120.);
    }
    assert!((a.x - b.x).abs() < 1e-8)
}
