use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_plan_path() -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("sigmaos_mintstick_{nanos}.plan"))
}

#[test]
fn cli_add_list_remove_and_clear_roundtrip() {
    // Arrange
    let plan = temp_plan_path();
    let bin = env!("CARGO_BIN_EXE_sigmaos_mintstick");

    // Act
    let add1 = Command::new(bin)
        .arg("add")
        .arg(&plan)
        .arg("echo step1")
        .output()
        .expect("run add1");
    let add2 = Command::new(bin)
        .arg("add")
        .arg(&plan)
        .arg("echo step2")
        .output()
        .expect("run add2");
    let list1 = Command::new(bin)
        .arg("list")
        .arg(&plan)
        .output()
        .expect("run list");
    let remove = Command::new(bin)
        .arg("remove")
        .arg(&plan)
        .arg("1")
        .output()
        .expect("run remove");
    let clear = Command::new(bin)
        .arg("clear")
        .arg(&plan)
        .output()
        .expect("run clear");
    let _ = fs::remove_file(&plan);

    // Assert
    assert!(add1.status.success());
    assert!(add2.status.success());
    assert!(list1.status.success());
    let list_out = String::from_utf8_lossy(&list1.stdout);
    assert!(list_out.contains("echo step1"));
    assert!(list_out.contains("echo step2"));
    assert!(remove.status.success());
    assert!(clear.status.success());
}

#[test]
fn cli_rejects_unknown_command_and_help_succeeds() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos_mintstick");

    // Act
    let help = Command::new(bin).arg("--help").output().expect("run help");
    let bad = Command::new(bin).arg("bogus").output().expect("run bogus");

    // Assert
    assert!(help.status.success());
    assert!(!bad.status.success());
}
