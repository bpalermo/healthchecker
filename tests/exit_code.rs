use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

/// Answers one request with `status`, or accepts it and never answers. Listens on IPv4 only, while
/// the default host `localhost` can also resolve to ::1.
fn serve(status: Option<u16>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        match status {
            Some(status) => {
                let _ = stream.read(&mut [0; 1024]).unwrap();
                write!(stream, "HTTP/1.1 {status} X\r\ncontent-length: 0\r\n\r\n").unwrap();
            }
            None => sleep(Duration::from_secs(60)),
        }
    });
    port
}

/// Runs the binary and returns its exit code and stderr. Fails if it takes 5 seconds or more.
fn check(port: u16, args: &[&str]) -> (Option<i32>, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_healthchecker"))
        .args(["--port", &port.to_string()])
        .args(args)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() >= Duration::from_secs(5) {
            child.kill().unwrap();
            panic!("still running after 5 seconds");
        }
        sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    (output.status.code(), stderr)
}

fn assert_unhealthy(result: (Option<i32>, String), reason: &str) {
    assert_eq!(result.0, Some(1), "stderr: {}", result.1);
    assert!(result.1.contains(reason), "stderr: {}", result.1);
}

#[test]
fn expected_code() {
    assert_eq!(check(serve(Some(200)), &[]), (Some(0), String::new()));
}

#[test]
fn other_codes() {
    for status in [401, 500, 503] {
        assert_unhealthy(check(serve(Some(status)), &[]), &format!("got {status}"));
    }
}

#[test]
fn custom_code() {
    let args = ["--http-code", "401"];
    assert_eq!(check(serve(Some(401)), &args).0, Some(0));
    assert_unhealthy(check(serve(Some(200)), &args), "expected status code 401");
}

#[test]
fn out_of_range_code() {
    assert_unhealthy(check(serve(Some(200)), &["--http-code", "1"]), "got 200");
}

#[test]
fn refused_connection() {
    // Nothing listens on port 1.
    assert_unhealthy(check(1, &[]), "Connection refused");
}

#[test]
fn no_answer() {
    assert_unhealthy(check(serve(None), &[]), "no response within 3s");
    assert_unhealthy(check(serve(None), &["--timeout", "1"]), "within 1s");
}

#[test]
fn invalid_path() {
    assert_unhealthy(check(1, &["--path", "/a b"]), "invalid uri");
}
