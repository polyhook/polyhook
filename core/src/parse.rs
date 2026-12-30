mod assistant_reply;
mod event_kind_inference;
mod json_string_field;
mod session_and_agent_ids;
mod tool_input_and_output;
mod user_prompt;
mod vendor_event_name;
mod vendor_tool_name;

use crate::detect::detect_caller;
use crate::events::normalize_event;
use crate::hook_error::Error;
use crate::tools::normalize_tool;
use crate::types::{HookEvent, HookEventEvent};
use assistant_reply::{extract_reply, extract_transcript_path};
use event_kind_inference::infer_event;
use session_and_agent_ids::{extract_agent_id, extract_session_id};
use tool_input_and_output::{extract_input, extract_output};
use user_prompt::extract_prompt;
use vendor_event_name::extract_event_field;
use vendor_tool_name::extract_tool_field;

/// Parse raw stdin bytes into a normalized [`HookEvent`].
///
/// # Errors
///
/// [`Error::Parse`] when the bytes are not JSON.
pub fn parse_event(raw: &[u8]) -> Result<HookEvent, Error> {
    let val: serde_json::Value = serde_json::from_slice(raw).map_err(Error::Parse)?;

    let caller = detect_caller(&val);

    // --- tool name ---
    let raw_tool = extract_tool_field(&val, caller);
    let tool = raw_tool.map(|t| normalize_tool(&t, &caller));

    // --- input / output ---
    let input = extract_input(&val, caller);
    let output = extract_output(&val, caller);

    // --- event name ---
    // When the caller's event field is absent (e.g. a raw tool payload piped
    // without its `hook_event_name` envelope) or carries an unrecognized
    // value, fall back to inferring the event from the payload shape rather
    // than blindly labelling it a notification. A detected tool or input with
    // no output is a pending call (`tool:before`); with output it has already run
    // (`tool:after`); anything else stays a notification.
    let raw_event = extract_event_field(&val, caller);
    let event = if raw_event.is_empty() {
        infer_event(&tool, &input, &output)
    } else {
        normalize_event(&raw_event, &caller)
            .parse::<HookEventEvent>()
            .unwrap_or_else(|_| infer_event(&tool, &input, &output))
    };

    let prompt = if event == HookEventEvent::PromptSubmit {
        extract_prompt(&val, caller)
    } else {
        None
    };

    let transcript_path = extract_transcript_path(&val);
    let reply = if event == HookEventEvent::TurnStop {
        extract_reply(&val, caller, transcript_path.as_deref())
    } else {
        None
    };

    // --- session / agent ids ---
    let session_id = extract_session_id(&val);
    let agent_id = extract_agent_id(&val);

    Ok(HookEvent {
        event,
        tool,
        input,
        output,
        session_id,
        agent_id,
        caller,
        prompt,
        reply,
        transcript_path,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
