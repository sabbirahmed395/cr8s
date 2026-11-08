use reqwest::{StatusCode, blocking::Client};
use serde_json::{Value, json};
use std::{
    net::TcpStream,
    process::{Command, Stdio},
    sync::Once,
    thread,
    time::{Duration, Instant},
};

pub static APP_HOST: &'static str = "http://127.0.0.1:8000";
static START_SERVER: Once = Once::new();

pub fn ensure_app_running() {
    START_SERVER.call_once(|| {
        if TcpStream::connect("127.0.0.1:8000").is_ok() {
            return;
        }

        let server_bin = std::env::var("CARGO_BIN_EXE_server")
            .unwrap_or_else(|_| "target/debug/server".to_string());

        Command::new(server_bin)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("failed to start test server");

        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if TcpStream::connect("127.0.0.1:8000").is_ok() {
                return;
            }
            thread::sleep(Duration::from_millis(250));
        }

        panic!("test server did not start on 127.0.0.1:8000");
    });
}

pub fn create_test_rustacean(client: &Client) -> Value {
    ensure_app_running();

    let response = client
        .post(format!("{}/rustaceans", APP_HOST))
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    response.json().unwrap()
}

pub fn delete_test_rustacean(client: &Client, rustacean: Value) {
    ensure_app_running();

    let response = client
        .delete(format!("{}/rustaceans/{}", APP_HOST, rustacean["id"]))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

pub fn create_test_crate(client: &Client, rustacean: &Value) -> Value {
    ensure_app_running();

    let response = client
        .post(format!("{}/crates", APP_HOST))
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    response.json().unwrap()
}

pub fn delete_test_crate(client: &Client, a_crate: Value) {
    ensure_app_running();

    let response = client
        .delete(format!("{}/crates/{}", APP_HOST, a_crate["id"]))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
