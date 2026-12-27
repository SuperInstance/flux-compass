use flux_compass::{angle_between, diff, forward, Compass, Direction, Vec2};

#[test]
fn shortest_turn_wraps() {
    assert_eq!(diff(350.0, 10.0), 20.0);
    assert_eq!(diff(10.0, 350.0), -20.0);
    assert_eq!(diff(0.0, 180.0), 180.0);
    for a in (0..360).step_by(15) {
        for b in (0..360).step_by(15) {
            let d = diff(a as f64, b as f64);
            assert!((-180.0..=180.0).contains(&d));
        }
    }
}

#[test]
fn bearing_convention_y_south() {
    let o = Vec2 { x: 0.0, y: 0.0 };
    assert!((angle_between(o, Vec2 { x: 3.0, y: 4.0 }) - 143.13010235415598).abs() < 1e-9);
    assert_eq!(forward(0.0).y, -1.0); // north is -y
    assert_eq!(forward(90.0).x, 1.0);
}

#[test]
fn direction_sectors_and_settling() {
    let mut c = Compass::new(22.4);
    assert_eq!(c.direction(), Direction::N);
    c.set_heading(22.5);
    assert_eq!(c.direction(), Direction::NE);
    c.set_heading(337.5);
    assert_eq!(c.direction(), Direction::N);
    c.set_target(90.0);
    for _ in 0..10_000 {
        if c.tick(0.016) {
            break;
        }
    }
    assert_eq!(c.heading, 90.0);
}
