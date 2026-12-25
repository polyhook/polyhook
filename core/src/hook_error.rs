//! Every failure of reading an event and of writing a reply, with the text a
//! hook author can print as is.

/// Why the event was not read or the reply did not reach the agent.
///
/// Wrap it in the error type of your hook (`#[error(transparent)]`), so the
/// texts stay here.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The input stream failed before its end.
    #[error("cannot read the hook event. Check the hook registration. Cause: {0}")]
    Read(#[source] std::io::Error),
    /// The input is not JSON.
    #[error("the hook event is not valid JSON. Check the hook registration. Cause: {0}")]
    Parse(#[source] serde_json::Error),
    /// The reply, or its flush, failed.
    #[error(
        "cannot write the reply, so it did not reach the agent. Check the hook runner. Cause: {0}"
    )]
    Write(#[source] std::io::Error),
}

/// Keeps `?` working in a hook whose own error is still a `String`.
impl From<Error> for String {
    fn from(error: Error) -> Self {
        error.to_string()
    }
}
