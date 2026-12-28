//! Cline's file-hook payload, which nests the tool call in `preToolUse` or
//! `postToolUse` instead of using top-level fields.

use serde_json::{Map, Value};

fn tool_data(val: &Value) -> Option<&Value> {
    val.get("preToolUse").or_else(|| val.get("postToolUse"))
}

pub(super) fn tool_name(val: &Value) -> Option<&str> {
    tool_data(val)?.get("toolName")?.as_str()
}

/// The tool input. The Cline CLI stringifies the values in `parameters`, so its
/// typed `tool_call.input` wins when present.
pub(super) fn tool_input(val: &Value) -> Option<&Value> {
    val.get("tool_call")
        .and_then(|call| call.get("input"))
        .or_else(|| tool_data(val)?.get("parameters"))
}

/// The tool outcome. `result` is a plain string, so it is returned as an object
/// together with `success` and `executionTimeMs`.
pub(super) fn tool_output(val: &Value) -> Option<Value> {
    let mut data: Map<String, Value> = val.get("postToolUse")?.as_object()?.clone();
    data.remove("toolName");
    data.remove("parameters");
    Some(Value::Object(data))
}
