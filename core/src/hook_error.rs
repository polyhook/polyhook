//! Every failure of reading an event and of writing a response, with the text a
//! hook author can print as is.

/// Why the event was not read or the response did not reach the agent.
///
/// Wrap it in the error type of your hook (`#[error(transparent)]`), so the
/// texts stay here.
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The input stream failed before its end.
    #[error("cannot read the hook event. Run the hook from your agent, or send one JSON event to its standard input. Cause: {0}")]
    Read(#[source] std::io::Error),
    /// The input is not JSON.
    #[error("the hook event is not valid JSON. Run the hook from your agent, or send one JSON event to its standard input. Cause: {0}")]
    Parse(#[source] serde_json::Error),
    /// The response that an SDK passed to the WASM layer is not JSON.
    #[error("the hook response is not valid JSON. Check the values that the hook puts in the response, for example NaN or broken Unicode text. Cause: {0}")]
    Response(#[source] serde_json::Error),
    /// The event or the response did not turn into JSON.
    #[error("cannot build the JSON for the hook. Update the polyhook SDK. Cause: {0}")]
    Serialize(#[source] serde_json::Error),
    /// The write of the response, or its flush, failed.
    #[error(
        "cannot write the hook response, so it did not reach the agent. Check that the output is open and not full. Cause: {0}"
    )]
    Write(#[source] std::io::Error),
}

impl Error {
    /// The payload that carries this error over the WASM boundary.
    pub(crate) fn to_payload(&self) -> Vec<u8> {
        serde_json::json!({ "error": self.to_string() })
            .to_string()
            .into_bytes()
    }
}

/// The text, not the fields: `?` in `main` and `unwrap` print `Debug`, and the
/// person who runs the hook must see what to check.
impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

/// Keeps `?` working in a hook whose own error is still a `String`.
impl From<Error> for String {
    fn from(error: Error) -> Self {
        error.to_string()
    }
}
