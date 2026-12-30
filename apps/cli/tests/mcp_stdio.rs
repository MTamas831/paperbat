use std::io::Write;
use std::process::{Command, Stdio};

fn initialize(args: &[&str]) -> (String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_paperbat"))
        .arg("mcp")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}\n")
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    let stdout = String::from_utf8(result.stdout).unwrap();
    let response: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(response["id"], 1);
    (stdout, String::from_utf8(result.stderr).unwrap())
}

#[test]
fn unrestricted_stdio_warns_without_polluting_json_rpc() {
    let (_, warning) = initialize(&[]);
    assert!(warning.contains("--read-root"), "{warning}");
    assert!(warning.contains("--write-root"), "{warning}");
}

#[test]
fn warn_only_about_unrestricted_enabled_access() {
    let root = std::env::temp_dir();
    let root = root.to_str().unwrap();
    let (_, write_warning) = initialize(&["--read-root", root]);
    assert!(!write_warning.contains("--read-root"));
    assert!(write_warning.contains("--write-root"));
    let (_, read_warning) = initialize(&["--read-only"]);
    assert!(read_warning.contains("--read-root"));
    assert!(!read_warning.contains("--write-root"));
    let (_, restricted) = initialize(&["--read-root", root, "--write-root", root]);
    assert!(restricted.is_empty(), "{restricted}");
    let (_, restricted_read_only) = initialize(&["--read-root", root, "--read-only"]);
    assert!(restricted_read_only.is_empty(), "{restricted_read_only}");
}
