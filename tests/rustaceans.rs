use reqwest::{ blocking::Client, StatusCode };
use rocket::serde::json::{ serde_json::json, Value };

#[test]
fn test_get_rustaceans() {
    let client = Client::new();
    let response = client.get("http://127.0.0.1:8000/rustaceans").send().unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[test]
fn test_create_rustacean() {
    let client = Client::new();

    let response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let rustacean: Value = response.json().unwrap();

    assert_eq!(rustacean, json!({
        "id": rustacean["id"],
        "name": "Sabbir Ahmed",
        "email": "sabbirbogura285@gmail.com",
        "created_at": rustacean["created_at"]
    }))
}

#[test]
fn test_view_rustacean() {
    let client = Client::new();

    let response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let rustacean: Value = response.json().unwrap();

    let response = client.get(format!("http://127.0.0.1:8000/rustaceans/{}", rustacean["id"]))
        .send()
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);

    let rustacean: Value = response.json().unwrap();

    assert_eq!(rustacean, json!({
        "id": rustacean["id"],
        "name": "Sabbir Ahmed",
        "email": "sabbirbogura285@gmail.com",
        "created_at": rustacean["created_at"]
    }))
}

#[test]
fn test_update_rustacean() {
    let client = Client::new();

    let response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let rustacean: Value = response.json().unwrap();

    let response = client.put(format!("http://127.0.0.1:8000/rustaceans/{}", rustacean["id"]))
        .json(&json!({
            "name": "Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let rustacean: Value = response.json().unwrap();

    assert_eq!(rustacean, json!({
        "id": rustacean["id"],
        "name": "Ahmed",
        "email": "sabbirbogura285@gmail.com",
        "created_at": rustacean["created_at"]
    }))
}

#[test]
fn test_delete_rustacean() {
    let client = Client::new();

    let response = client.post("http://127.0.0.1:8000/rustaceans")
        .json(&json!({
            "name": "Sabbir Ahmed",
            "email": "sabbirbogura285@gmail.com"
        }))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let rustacean: Value = response.json().unwrap();

    let response = client.delete(format!("http://127.0.0.1:8000/rustaceans/{}", rustacean["id"]))
        .send()
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}