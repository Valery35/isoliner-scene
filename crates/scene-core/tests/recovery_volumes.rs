#![allow(clippy::unwrap_used, clippy::expect_used)]
use scene_core::mesh::body_volume;
use scene_format::read_package;
#[test]
fn three_scenes_have_analytical_volumes() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/recovery");
    let mut count = 0;
    for kind in ["boxes", "sloped", "rotated"] {
        let bytes = std::fs::read(format!("{dir}/recovery-{kind}.i3dscene")).unwrap();
        let package = read_package(&bytes).unwrap();
        assert_eq!(package.parts.len(), 4);
        for (i, body) in package.parts.iter().enumerate() {
            let i = i as f64;
            let expected = (4. + i) * (3. + i) * (2. + i + f64::from(u8::from(kind == "sloped")));
            let got = body_volume(body).unwrap();
            assert!(
                (got - expected).abs() < 0.0001,
                "{}: {got} vs {expected}",
                body.name
            );
            count += 1;
        }
    }
    assert_eq!(count, 12);
}
