use std::env;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::{Client, Response};
use serde_json::Value;
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, PgConnection};

const STARTUP_ATTEMPTS: u32 = 120;
const STARTUP_RETRY_DELAY: Duration = Duration::from_millis(250);

/// A Krynon server running on its own, freshly created database.
pub struct TestServer {
    process: Child,
    client: Client,
    base_url: String,
    database: String,
}

impl TestServer {
    /// Creates an empty database, starts the server on it and waits until it answers.
    ///
    /// The PostgreSQL server is read from the `POSTGRES_*` environment variables.
    ///
    /// # Panics
    ///
    /// Panics when PostgreSQL is unreachable or when the server does not start.
    pub async fn start() -> Self {
        let database = unique_database_name();
        execute_as_admin(&format!("CREATE DATABASE {database}")).await;

        let port = free_port();
        let process = Command::new(env!("CARGO_BIN_EXE_krynon"))
            .env("POSTGRES_DB", &database)
            .env("DIOXUS_PUBLIC_PATH", env!("CARGO_TARGET_TMPDIR"))
            .env("IP", "127.0.0.1")
            .env("PORT", port.to_string())
            .stdout(Stdio::null())
            .spawn()
            .expect("the server binary starts");

        let mut server = Self {
            process,
            client: Client::new(),
            base_url: format!("http://127.0.0.1:{port}"),
            database,
        };
        server.wait_until_ready().await;
        server
    }

    /// Sends `input` to a creation route, without any credentials.
    pub async fn create(&self, path: &str, input: Value) -> Response {
        self.client
            .post(format!("{}{path}", self.base_url))
            .json(&serde_json::json!({ "input": input }))
            .send()
            .await
            .expect("the server answers")
    }

    /// Returns everything the application displays.
    pub async fn app_data(&self) -> Value {
        self.client
            .get(format!("{}/api/app-data/en", self.base_url))
            .send()
            .await
            .expect("the server answers")
            .json()
            .await
            .expect("the application data is JSON")
    }

    /// Runs a statement on the database of this server.
    pub async fn execute_sql(&self, statement: &str) {
        let mut connection = connect(&self.database).await;
        sqlx::raw_sql(statement)
            .execute(&mut connection)
            .await
            .expect("the statement succeeds");
    }

    /// Stops the server and deletes its database.
    pub async fn stop(mut self) {
        self.kill();
        execute_as_admin(&format!("DROP DATABASE {} WITH (FORCE)", self.database)).await;
    }

    async fn wait_until_ready(&mut self) {
        let url = format!("{}/api/supported-languages", self.base_url);
        for _ in 0..STARTUP_ATTEMPTS {
            let response = self.client.get(&url).send().await;
            if response.is_ok_and(|response| response.status().is_success()) {
                return;
            }
            if let Ok(Some(status)) = self.process.try_wait() {
                panic!(
                    "the server stopped ({status}): check the database settings and build the \
                     tests with `--no-default-features --features server`"
                );
            }
            tokio::time::sleep(STARTUP_RETRY_DELAY).await;
        }
        panic!("the server did not become ready");
    }

    fn kill(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.kill();
    }
}

fn unique_database_name() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_nanos();
    format!("krynon_test_{timestamp}")
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a local port is available")
        .port()
}

fn required_variable(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} must be set to run the end-to-end tests"))
}

async fn connect(database: &str) -> PgConnection {
    let port = required_variable("POSTGRES_PORT")
        .parse()
        .expect("POSTGRES_PORT is a port number");
    PgConnectOptions::new_without_pgpass()
        .host(&required_variable("POSTGRES_HOST"))
        .port(port)
        .username(&required_variable("POSTGRES_USER"))
        .password(&required_variable("POSTGRES_PASSWORD"))
        .database(database)
        .connect()
        .await
        .expect("PostgreSQL is reachable")
}

async fn execute_as_admin(statement: &str) {
    let mut connection = connect("postgres").await;
    sqlx::raw_sql(statement)
        .execute(&mut connection)
        .await
        .expect("the test user can manage databases");
}
