use video_ligero::*;
#[test]
fn targets() {
    for (p, b) in [
        (30, 7_000_000_000),
        (52, 4_800_000_000),
        (75, 2_500_000_000),
    ] {
        assert_eq!(target_bytes(10_000_000_000, p).unwrap(), b);
    }
}
#[test]
fn boundaries() {
    assert_eq!(
        split_times(100., 5).unwrap(),
        "20.000000,40.000000,60.000000,80.000000"
    );
    assert!(split_times(100., 1).is_err());
    assert!(split_times(f64::NAN, 3).is_err());
}
#[test]
fn bitrate() {
    let (v, a) = bitrate_plan(10_000_000, 60., 52, true).unwrap();
    assert!(v > 400_000 && a == 128_000);
    assert!(bitrate_plan(1000, 60., 75, true).is_err());
}
