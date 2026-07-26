use reqwest::{ blocking::Client, StatusCode };
use rocket::serde::json::{ Value, serde_json::json };

#[test]
fn test_get_crates() {
    let client = Client::new();
    let response = client.get("http://127.0.0.1:8000/crates").send().unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[test]
fn test_create_crates() {
    let client = Client::new();
    let rustacean_response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    let rustacean: Value = rustacean_response.json().unwrap();

    let crate_response = client.post("http://127.0.0.1:8000/crates")
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    assert_eq!(crate_response.status(), StatusCode::CREATED);

    let a_crate: Value = crate_response.json().unwrap();

    assert_eq!(a_crate, json!({
        "id": a_crate["id"],
        "rustacean_id": rustacean["id"],
        "name": "foo",
        "code": "bar",
        "version": "0.1",
        "description": "foo bar",
        "created_at": a_crate["created_at"]
    }));
}

#[test]
fn test_view_crates() {
    let client = Client::new();
    let rustacean_response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    let rustacean: Value = rustacean_response.json().unwrap();

    let crate_response = client.post("http://127.0.0.1:8000/crates")
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    let a_crate: Value = crate_response.json().unwrap();

    let crate_view = client.get(format!("http://127.0.0.1:8000/crates/{}", a_crate["id"]))
        .send()
        .unwrap();

    assert_eq!(crate_view.status(), StatusCode::OK);

    let crate_view_response: Value = crate_view.json().unwrap();

    assert_eq!(crate_view_response, json!({
        "id": a_crate["id"],
        "rustacean_id": rustacean["id"],
        "name": "foo",
        "code": "bar",
        "version": "0.1",
        "description": "foo bar",
        "created_at": a_crate["created_at"]
    }));
}

#[test]
fn test_update_crates() {
    let client = Client::new();
    let rustacean_response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    let rustacean: Value = rustacean_response.json().unwrap();

    let crate_response = client.post("http://127.0.0.1:8000/crates")
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    let a_crate: Value = crate_response.json().unwrap();

    let crate_update = client.put(format!("http://127.0.0.1:8000/crates/{}", a_crate["id"]))
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo1",
            "code": "bar1",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    assert_eq!(crate_update.status(), StatusCode::OK);

    let crate_update_response: Value = crate_update.json().unwrap();

    assert_eq!(crate_update_response, json!({
        "id": a_crate["id"],
        "rustacean_id": rustacean["id"],
        "name": "foo1",
        "code": "bar1",
        "version": "0.1",
        "description": "foo bar",
        "created_at": a_crate["created_at"]
    }));
}

#[test]
fn test_delete_crates() {
    let client = Client::new();
    let rustacean_response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    let rustacean: Value = rustacean_response.json().unwrap();

    let crate_response = client.post("http://127.0.0.1:8000/crates")
        .json(&json!({
            "rustacean_id": rustacean["id"],
            "name": "foo",
            "code": "bar",
            "version": "0.1",
            "description": "foo bar"
        }))
        .send()
        .unwrap();

    let a_crate: Value = crate_response.json().unwrap();

    let crate_delete = client.delete(format!("http://127.0.0.1:8000/crates/{}", a_crate["id"]))
        .send()
        .unwrap();

    assert_eq!(crate_delete.status(), StatusCode::NO_CONTENT);
}
