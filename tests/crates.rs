use reqwest::{StatusCode, blocking::Client};
use serde_json::{Value, json};

pub mod common;

#[test]
fn test_get_crates() {
    // Setup
    common::ensure_app_running();
    let client = Client::new();
    let rustacean: Value = common::create_test_rustacean(&client);
    let a_crate: Value = common::create_test_crate(&client, &rustacean);
    let b_crate: Value = common::create_test_crate(&client, &rustacean);

    // Test
    let response = client
        .get(format!("{}/crates", common::APP_HOST))
        .send()
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let json: Value = response.json().unwrap();
    assert!(json.as_array().unwrap().contains(&a_crate));
    assert!(json.as_array().unwrap().contains(&b_crate));

    // Cleanup
    common::delete_test_crate(&client, a_crate);
    common::delete_test_crate(&client, b_crate);
    common::delete_test_rustacean(&client, rustacean);
}

#[test]
fn test_create_crates() {
    // Setup
    common::ensure_app_running();
    let client = Client::new();
    let rustacean: Value = common::create_test_rustacean(&client);
    let a_crate: Value = common::create_test_crate(&client, &rustacean);

    // Test
    assert_eq!(
        a_crate,
        json!({
            "id": a_crate["id"],
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar",
            "created_at": a_crate["created_at"]
        })
    );

    // Cleanup
    common::delete_test_crate(&client, a_crate);
    common::delete_test_rustacean(&client, rustacean);
}

#[test]
fn test_view_crates() {
    // Setup
    common::ensure_app_running();
    let client = Client::new();
    let rustacean: Value = common::create_test_rustacean(&client);
    let a_crate: Value = common::create_test_crate(&client, &rustacean);

    // Test
    let crate_view = client
        .get(format!("{}/crates/{}", common::APP_HOST, a_crate["id"]))
        .send()
        .unwrap();
    assert_eq!(crate_view.status(), StatusCode::OK);
    let crate_view_response: Value = crate_view.json().unwrap();
    assert_eq!(
        crate_view_response,
        json!({
            "id": a_crate["id"],
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar",
            "created_at": a_crate["created_at"]
        })
    );

    // Cleanup
    common::delete_test_crate(&client, a_crate);
    common::delete_test_rustacean(&client, rustacean);
}

#[test]
fn test_update_crates() {
    // Setup
    common::ensure_app_running();
    let client = Client::new();
    let rustacean: Value = common::create_test_rustacean(&client);
    let a_crate: Value = common::create_test_crate(&client, &rustacean);

    // Test
    let crate_update = client.put(format!("{}/crates/{}", common::APP_HOST, a_crate["id"]))
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo1",
            "code": "bar1",
            "version": "0.1",
            "description": "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum."
        }))
        .send()
        .unwrap();
    assert_eq!(crate_update.status(), StatusCode::OK);
    let crate_update_response: Value = crate_update.json().unwrap();
    assert_eq!(
        crate_update_response,
        json!({
            "id": a_crate["id"],
            "rustacean_id": rustacean["id"],
            "name": "foo1",
            "code": "bar1",
            "version": "0.1",
            "description": "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.",
            "created_at": a_crate["created_at"]
        })
    );

    // Cleanup
    common::delete_test_crate(&client, a_crate);
    common::delete_test_rustacean(&client, rustacean);
}

#[test]
fn test_delete_crates() {
    // Setup
    common::ensure_app_running();
    let client = Client::new();
    let rustacean: Value = common::create_test_rustacean(&client);
    let a_crate: Value = common::create_test_crate(&client, &rustacean);

    // Test
    let crate_delete = client
        .delete(format!("{}/crates/{}", common::APP_HOST, a_crate["id"]))
        .send()
        .unwrap();
    assert_eq!(crate_delete.status(), StatusCode::NO_CONTENT);

    // Cleanup
    common::delete_test_rustacean(&client, rustacean);
}

#[test]
fn test_non_existing_crates_should_return_404() {
    common::ensure_app_running();
    let client = Client::new();

    let response = client
        .get(format!("{}/crates/{}", common::APP_HOST, 1))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
