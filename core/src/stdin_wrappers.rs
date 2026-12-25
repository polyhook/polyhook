use crate::{read_from, respond_to, Error, HookEvent, HookResponse};

/// Read the hook event from stdin. The errors are those of [`read_from`].
pub fn read() -> Result<HookEvent, Error> {
    read_from(&mut std::io::stdin())
}

/// Write the response to stdout and flush it. The errors are those of [`respond_to`].
pub fn respond(response: &HookResponse) -> Result<(), Error> {
    respond_to(&mut std::io::stdout(), response)
}
