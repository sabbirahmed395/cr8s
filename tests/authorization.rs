use reqwest::{StatusCode, blocking::Client};
use serde_json::{Value, json};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod common;

#[test]
fn test_login() {
    common::ensure_app_running();

    let username = format!(
        "test_admin_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );

    let cli_bin =
        std::env::var("CARGO_BIN_EXE_cli").unwrap_or_else(|_| "target/debug/cli".to_string());

    let output = Command::new(cli_bin)
        .arg("users")
        .arg("create")
        .arg(&username)
        .arg("1234")
        .arg("test_admin")
        .output()
        .unwrap();

    println!("{:?}", output);
    assert!(output.status.success());

    let client = Client::new();

    let response = client
        .post(format!("{}/login", common::APP_HOST))
        .json(&json!({
            "username": username,
            "password": "1234"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json: Value = response.json().unwrap();
    assert!(json.get("token").is_some());
    assert_eq!(json["token"].as_str().unwrap().len(), 128);

    let response = client
        .post(format!("{}/login", common::APP_HOST))
        .json(&json!({
            "username": username,
            "password": "12345"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
