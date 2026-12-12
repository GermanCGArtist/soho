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
    run(&["audit", "repo"]);
    run(&["verify", "repo"]);
    fs::remove_file(root.join("repo/SOHO")).unwrap();
    run(&["repair", "repo"]);
    run(&["restore", "repo", "first", "output"]);
    assert_eq!(fs::read(root.join("output/level.dat")).unwrap(), b"fixture");
    fs::remove_dir_all(root).unwrap();
}
