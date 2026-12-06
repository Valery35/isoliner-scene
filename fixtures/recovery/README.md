# Synthetic scene-volume controls

These three generated teaching fixtures are not the original local scenes.
Each has four closed bodies: boxes, sloped-top prisms, or rotated boxes.
`volumes.csv` lists the analytical and read-back volumes in cubic metres.

Run `cargo test --locked -p scene-core --test recovery_volumes` from the
repository root. The test reads the bundled packages and computes the
volumes independently of their recorded CSV values.
