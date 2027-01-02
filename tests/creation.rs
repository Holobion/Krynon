//! End-to-end tests of the creation routes. They need a PostgreSQL server, so they are ignored by
//! default. See `CONTRIBUTING.md` for the command that runs them.
#![cfg(feature = "server")]

mod support;

use reqwest::StatusCode;
use serde_json::{json, Value};
use support::TestServer;

const CATEGORIES: &str = "/api/categories";
const PRODUCT_TYPES: &str = "/api/product-types";
const PRODUCTS: &str = "/api/products";

fn translations(name: &str) -> Value {
    json!([{ "locale": "en", "name": name, "description": "A description" }])
}

fn category(name: &str) -> Value {
    json!({ "emoji": "📚", "translations": translations(name) })
}

fn product_type(name: &str, category_id: &str) -> Value {
    json!({ "emoji": "📖", "translations": translations(name), "category_ids": [category_id] })
}

fn product(product_type_id: &str) -> Value {
    json!({
        "product_type_id": product_type_id,
        "price": 12.5,
        "quantity": 1.0,
        "unit": "piece",
        "translations": translations("Dune"),
        "scores": { "durability": 7.0 },
    })
}

fn with(mut input: Value, field: &str, value: Value) -> Value {
    input[field] = value;
    input
}

async fn created_id(server: &TestServer, path: &str, input: Value) -> String {
    let response = server.create(path, input).await;
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    let created: Value = response.json().await.expect("the created item is JSON");
    created["id"].as_str().expect("an id").to_string()
}

fn find<'a>(app_data: &'a Value, collection: &str, id: &str) -> Option<&'a Value> {
    app_data[collection]
        .as_array()
        .expect("a list")
        .iter()
        .find(|item| item["id"] == id)
}

fn item_count(app_data: &Value) -> usize {
    ["categories", "product_types", "products"]
        .iter()
        .map(|collection| app_data[collection].as_array().expect("a list").len())
        .sum()
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server"]
async fn visitors_can_create_items_on_a_fresh_database() {
    let server = TestServer::start().await;

    let category_id = created_id(&server, CATEGORIES, category("Books")).await;
    let product_type_id =
        created_id(&server, PRODUCT_TYPES, product_type("Novels", &category_id)).await;
    let product_id = created_id(&server, PRODUCTS, product(&product_type_id)).await;

    let app_data = server.app_data().await;
    let stored_category = find(&app_data, "categories", &category_id).expect("the category");
    assert_eq!(stored_category["translations"]["en"]["name"], "Books");
    let stored_type = find(&app_data, "product_types", &product_type_id).expect("the type");
    assert_eq!(stored_type["category_ids"], json!([category_id]));
    let stored_product = find(&app_data, "products", &product_id).expect("the product");
    assert_eq!(stored_product["price"], 12.5);
    assert_eq!(stored_product["scores"], json!({ "durability": 7.0 }));

    server.stop().await;
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server"]
async fn visitors_can_create_items_with_only_a_french_name() {
    let server = TestServer::start().await;
    let in_french = |input: Value, name: &str| {
        with(
            input,
            "translations",
            json!([{ "locale": "fr", "name": name }]),
        )
    };

    let category_input = in_french(category("Books"), "Livres");
    let category_id = created_id(&server, CATEGORIES, category_input).await;
    let product_type_input = in_french(product_type("Novels", &category_id), "Romans");
    let product_type_id = created_id(&server, PRODUCT_TYPES, product_type_input).await;
    let product_input = in_french(product(&product_type_id), "Le Petit Prince");
    let product_id = created_id(&server, PRODUCTS, product_input).await;

    let app_data = server.app_data().await;
    for (collection, id, name) in [
        ("categories", &category_id, "Livres"),
        ("product_types", &product_type_id, "Romans"),
        ("products", &product_id, "Le Petit Prince"),
    ] {
        let stored = find(&app_data, collection, id).expect("the created item");
        assert_eq!(stored["translations"], json!({ "fr": { "name": name } }));
    }

    server.stop().await;
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server"]
async fn invalid_inputs_are_refused_and_nothing_is_stored() {
    let server = TestServer::start().await;
    let count_before = item_count(&server.app_data().await);
    let valid_product = product("coffee");

    for (path, input, expected_reason) in [
        (CATEGORIES, category(&"a".repeat(101)), "name"),
        (
            CATEGORIES,
            with(category("Books"), "emoji", json!("")),
            "emoji",
        ),
        (
            CATEGORIES,
            with(category("Books"), "translations", json!([])),
            "non-empty name",
        ),
        (
            PRODUCT_TYPES,
            product_type(&"a".repeat(101), "food"),
            "name",
        ),
        (
            PRODUCT_TYPES,
            product_type("Novels", "missing"),
            "does not exist",
        ),
        (PRODUCTS, product("missing"), "does not exist"),
        (
            PRODUCTS,
            with(valid_product.clone(), "price", json!(-1.0)),
            "price",
        ),
        (
            PRODUCTS,
            with(valid_product.clone(), "quantity", json!(0.0)),
            "quantity",
        ),
        (
            PRODUCTS,
            with(
                valid_product.clone(),
                "scores",
                json!({ "durability": 11.0 }),
            ),
            "score",
        ),
        (
            PRODUCTS,
            with(valid_product, "scores", json!({ "missing": 5.0 })),
            "does not exist",
        ),
    ] {
        let response = server.create(path, input).await;
        let status = response.status();
        let body = response.text().await.expect("a body");
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {body}");
        assert!(body.contains(expected_reason), "{path}: {body}");
    }

    assert_eq!(item_count(&server.app_data().await), count_before);
    server.stop().await;
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server"]
async fn oversized_requests_are_refused_and_the_server_keeps_running() {
    let server = TestServer::start().await;

    let response = server
        .create(CATEGORIES, category(&"a".repeat(3 * 1024 * 1024)))
        .await;

    assert!(!response.status().is_success(), "{}", response.status());
    created_id(&server, CATEGORIES, category("Books")).await;
    server.stop().await;
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server"]
async fn database_failures_do_not_reveal_their_details() {
    let server = TestServer::start().await;
    server
        .execute_sql(
            "ALTER TABLE categories RENAME TO hidden_categories;
             ALTER TABLE product_types RENAME TO hidden_product_types;
             ALTER TABLE products RENAME TO hidden_products;",
        )
        .await;

    for (path, input) in [
        (CATEGORIES, category("Books")),
        (PRODUCT_TYPES, product_type("Novels", "food")),
        (PRODUCTS, product("coffee")),
    ] {
        let response = server.create(path, input).await;
        assert_eq!(
            response.status(),
            StatusCode::INTERNAL_SERVER_ERROR,
            "{path}"
        );
        let body = response.text().await.expect("a body");
        assert!(
            body.contains("An internal error occurred"),
            "{path}: {body}"
        );
        assert!(!body.contains("relation"), "{path}: {body}");
    }

    server.stop().await;
}
