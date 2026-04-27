use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_stewardship() {
    let mut cmd = Command::cargo_bin("paddock").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(contains("Rangeland grazing science"));
}

#[test]
fn demo_report_runs_by_default() {
    let mut cmd = Command::cargo_bin("paddock").unwrap();
    cmd.assert()
        .success()
        .stdout(contains("Paddock stewardship report"))
        .stdout(contains("Community Room A"));
}

#[test]
fn demo_flag_is_accepted() {
    let mut cmd = Command::cargo_bin("paddock").unwrap();
    cmd.arg("--demo");
    cmd.assert()
        .success()
        .stdout(contains("Fairness: largest group share"));
}
