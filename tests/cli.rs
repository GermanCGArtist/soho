use std::{fs, process::Command};

#[test]
fn cli_can_reopen_repository_after_locking() {
    let root = std::env::temp_dir().join(format!(
        "soho-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let input = root.join("input");
    fs::create_dir(&input).unwrap();
    fs::write(input.join("level.dat"), b"fixture").unwrap();
    let run = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_soho"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    run(&["init", "repo"]);
    run(&["backup", "repo", "input", "first"]);
    run(&["index", "repo"]);
    run(&["index", "repo"]);
    // A later snapshot can reference the earlier generation's cached objects.
    run(&["backup", "repo", "input", "second"]);
    run(&["restore", "repo", "second", "mixed"]);
    assert_eq!(fs::read(root.join("mixed/level.dat")).unwrap(), b"fixture");
    run(&["index", "repo"]);
    run(&["restore", "repo", "second", "indexed"]);
    assert_eq!(
        fs::read(root.join("indexed/level.dat")).unwrap(),
        b"fixture"
    );
    fs::write(root.join("repo/restore.soho-map1"), b"broken index").unwrap();
    run(&["restore", "repo", "second", "mapped-fallback"]);
    assert_eq!(
        fs::read(root.join("mapped-fallback/level.dat")).unwrap(),
        b"fixture"
    );
    for item in root.join("repo").read_dir().unwrap() {
        let p = item.unwrap().path();
        if p.extension().is_some_and(|x| x == "soho-idx1") {
            fs::write(p, b"truncated").unwrap();
        }
    }
    run(&["restore", "repo", "second", "fallback"]);
    assert_eq!(
        fs::read(root.join("fallback/level.dat")).unwrap(),
        b"fixture"
    );
    run(&["index", "repo"]);
    run(&["audit", "repo"]);
    run(&["verify", "repo"]);
    fs::remove_file(root.join("repo/SOHO")).unwrap();
    run(&["repair", "repo"]);
    run(&["restore", "repo", "first", "output"]);
    assert_eq!(fs::read(root.join("output/level.dat")).unwrap(), b"fixture");
    fs::remove_dir_all(root).unwrap();
}
