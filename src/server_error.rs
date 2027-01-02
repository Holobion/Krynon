use dioxus::prelude::*;

const BAD_REQUEST: u16 = 400;
const INTERNAL_SERVER_ERROR: u16 = 500;
const INTERNAL_ERROR_MESSAGE: &str = "An internal error occurred. Please try again later.";
const UNKNOWN_REFERENCE_MESSAGE: &str = "A referenced item does not exist";

/// Builds the HTTP 400 error returned when a client sends unacceptable input.
///
/// `reason` is shown to the client, so it must not contain internal details.
pub fn rejected_input(reason: impl ToString) -> ServerFnError {
    client_error(reason.to_string(), BAD_REQUEST)
}

/// Converts a database error into an error that is safe to send to a client.
///
/// A reference to a missing row becomes an HTTP 400 error. Any other failure is logged with its
/// details and becomes a generic HTTP 500 error.
pub fn database_error(error: sqlx::Error) -> ServerFnError {
    let is_unknown_reference = error
        .as_database_error()
        .is_some_and(|cause| cause.is_foreign_key_violation());
    if is_unknown_reference {
        return rejected_input(UNKNOWN_REFERENCE_MESSAGE);
    }

    error!("database operation failed: {error}");
    client_error(INTERNAL_ERROR_MESSAGE.to_string(), INTERNAL_SERVER_ERROR)
}

fn client_error(message: String, code: u16) -> ServerFnError {
    ServerFnError::ServerError {
        message,
        code,
        details: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_errors_do_not_reveal_their_details() {
        let error = database_error(sqlx::Error::Protocol("secret_table is broken".to_string()));

        assert_eq!(
            error,
            client_error(INTERNAL_ERROR_MESSAGE.to_string(), INTERNAL_SERVER_ERROR)
        );
    }

    #[test]
    fn rejected_input_is_a_bad_request_with_its_reason() {
        assert_eq!(
            rejected_input("price is too high"),
            client_error("price is too high".to_string(), BAD_REQUEST)
        );
    }
}
