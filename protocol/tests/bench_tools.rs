// =============================================================================
// EH3D-DRILLPRO - protocol/tests/bench_tools.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the bench tools of `examples/` must not do, read from their sources.

#[test]
fn no_bench_tool_goes_on_after_a_handshake_that_failed() {
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut checked = 0;
    for entry in std::fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("println!(\"handshake: {:?}\", connect("),
            "{}",
            path.display()
        );
        assert!(!text.contains("\"--token\""), "{}", path.display());
        checked += 1;
    }
    assert!(checked > 5);
}
