//! Event kind inference from the payload shape, for payloads without a usable event name.

use crate::types::HookEventEvent;

/// Infer the normalized event kind from the payload shape when no usable
/// vendor event name is available. A recognized tool (or a bare tool input,
/// e.g. `{"command": "..."}` piped without any envelope) with no output is a
/// pending tool call; with output it has already run; otherwise there is
/// nothing actionable, so treat it as a notification.
pub(super) fn infer_event(
    tool: &Option<String>,
    input: &Option<serde_json::Map<String, serde_json::Value>>,
    output: &Option<serde_json::Map<String, serde_json::Value>>,
) -> HookEventEvent {
    let has_call = tool.is_some() || input.is_some();
    match (has_call, output) {
        (true, Some(_)) => HookEventEvent::ToolAfter,
        (true, None) => HookEventEvent::ToolBefore,
        (false, _) => HookEventEvent::Notification,
    }
}
