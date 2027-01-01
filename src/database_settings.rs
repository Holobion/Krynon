use std::fmt;

use sqlx::postgres::PgConnectOptions;

const HOST_VARIABLE: &str = "POSTGRES_HOST";
const PORT_VARIABLE: &str = "POSTGRES_PORT";
const USER_VARIABLE: &str = "POSTGRES_USER";
const PASSWORD_VARIABLE: &str = "POSTGRES_PASSWORD";
const DATABASE_VARIABLE: &str = "POSTGRES_DB";

const DEFAULT_PORT: u16 = 5432;

/// Settings needed to connect to the PostgreSQL server.
///
/// `Debug` is deliberately not implemented, so the password cannot be logged by accident.
pub struct DatabaseSettings {
    host: String,
    port: u16,
    user: String,
    password: String,
    database: String,
}

/// Reason why the database settings could not be read from the environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseSettingsError {
    /// A required variable is absent or empty.
    MissingVariable(&'static str),
    /// The port is not a number between 1 and 65535.
    InvalidPort(String),
}

impl fmt::Display for DatabaseSettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingVariable(name) => {
                write!(formatter, "environment variable {name} must be set")
            }
            Self::InvalidPort(value) => write!(
                formatter,
                "environment variable {PORT_VARIABLE} must be a port number, got \"{value}\""
            ),
        }
    }
}

impl std::error::Error for DatabaseSettingsError {}

impl DatabaseSettings {
    /// Reads the settings from the `POSTGRES_*` environment variables.
    ///
    /// `POSTGRES_PORT` is optional and defaults to 5432; the other variables are required.
    ///
    /// # Errors
    ///
    /// Returns a [`DatabaseSettingsError`] when a required variable is absent or empty, or when
    /// the port is not valid.
    pub fn from_env() -> Result<Self, DatabaseSettingsError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Converts the settings into connection options for the `sqlx` pool.
    pub fn connect_options(&self) -> PgConnectOptions {
        PgConnectOptions::new_without_pgpass()
            .host(&self.host)
            .port(self.port)
            .username(&self.user)
            .password(&self.password)
            .database(&self.database)
    }

    fn from_lookup(
        lookup: impl Fn(&'static str) -> Option<String>,
    ) -> Result<Self, DatabaseSettingsError> {
        let optional = |name| lookup(name).filter(|value| !value.is_empty());
        let required = |name| optional(name).ok_or(DatabaseSettingsError::MissingVariable(name));

        Ok(Self {
            host: required(HOST_VARIABLE)?,
            port: optional(PORT_VARIABLE).map_or(Ok(DEFAULT_PORT), parse_port)?,
            user: required(USER_VARIABLE)?,
            password: required(PASSWORD_VARIABLE)?,
            database: required(DATABASE_VARIABLE)?,
        })
    }
}

fn parse_port(value: String) -> Result<u16, DatabaseSettingsError> {
    match value.parse() {
        Ok(port) if port > 0 => Ok(port),
        _ => Err(DatabaseSettingsError::InvalidPort(value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPLETE_ENVIRONMENT: [(&str, &str); 5] = [
        (HOST_VARIABLE, "db.example.com"),
        (PORT_VARIABLE, "5433"),
        (USER_VARIABLE, "krynon"),
        (PASSWORD_VARIABLE, "p@ss/w:rd#?%"),
        (DATABASE_VARIABLE, "krynon_db"),
    ];

    fn settings_with(
        overridden: &str,
        replacement: Option<&str>,
    ) -> Result<DatabaseSettings, DatabaseSettingsError> {
        DatabaseSettings::from_lookup(|name| {
            if name == overridden {
                return replacement.map(str::to_string);
            }
            COMPLETE_ENVIRONMENT
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn reads_every_variable() {
        let settings = settings_with("", None).ok().expect("settings are complete");

        assert_eq!(settings.host, "db.example.com");
        assert_eq!(settings.port, 5433);
        assert_eq!(settings.user, "krynon");
        assert_eq!(settings.password, "p@ss/w:rd#?%");
        assert_eq!(settings.database, "krynon_db");
    }

    #[test]
    fn port_defaults_to_5432_when_absent_or_empty() {
        for replacement in [None, Some("")] {
            let settings = settings_with(PORT_VARIABLE, replacement)
                .ok()
                .expect("the port is optional");
            assert_eq!(settings.port, DEFAULT_PORT);
        }
    }

    #[test]
    fn required_variables_must_be_present_and_not_empty() {
        for name in [
            HOST_VARIABLE,
            USER_VARIABLE,
            PASSWORD_VARIABLE,
            DATABASE_VARIABLE,
        ] {
            for replacement in [None, Some("")] {
                assert_eq!(
                    settings_with(name, replacement).err(),
                    Some(DatabaseSettingsError::MissingVariable(name))
                );
            }
        }
    }

    #[test]
    fn rejects_invalid_ports() {
        for port in ["0", "65536", "-1", "abc", "tcp://10.0.0.1:5432"] {
            assert_eq!(
                settings_with(PORT_VARIABLE, Some(port)).err(),
                Some(DatabaseSettingsError::InvalidPort(port.to_string()))
            );
        }
    }

    #[test]
    fn connect_options_use_the_settings() {
        let options = settings_with("", None)
            .ok()
            .expect("settings are complete")
            .connect_options();

        assert_eq!(options.get_host(), "db.example.com");
        assert_eq!(options.get_port(), 5433);
        assert_eq!(options.get_username(), "krynon");
        assert_eq!(options.get_database(), Some("krynon_db"));
    }
}
