use super::serialize_response;
use crate::{CallerKind, HookResponse};
use serde_json::json;

#[test]
fn claude_code_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::ClaudeCode);
    assert_eq!(val, json!({}));
}
#[test]
fn pi_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Pi);
    assert_eq!(val, json!({}));
}

#[test]
fn claude_code_block() {
    // serialize_response has no event context → falls back to decision:block
    let val = serialize_response(&HookResponse::block("not allowed"), &CallerKind::ClaudeCode);
    assert_eq!(val["decision"], json!("block"));
    assert_eq!(val["reason"], json!("not allowed"));
}

#[test]
fn claude_code_pre_tool_use_block_uses_hook_specific_output() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::block("not allowed"),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolBefore),
    );
    assert_eq!(
        val["hookSpecificOutput"]["hookEventName"],
        json!("PreToolUse")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecision"],
        json!("deny")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecisionReason"],
        json!("not allowed")
    );
    assert_eq!(
        val["hookSpecificOutput"]["additionalContext"],
        serde_json::Value::Null
    );
}
#[test]
fn pi_pre_tool_use_block_uses_hook_specific_output() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::block("not allowed"),
        CallerKind::Pi,
        Some(HookEventEvent::ToolBefore),
    );
    assert_eq!(
        val["hookSpecificOutput"]["hookEventName"],
        json!("PreToolUse")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecision"],
        json!("deny")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecisionReason"],
        json!("not allowed")
    );
    assert_eq!(
        val["hookSpecificOutput"]["additionalContext"],
        serde_json::Value::Null
    );
}

#[test]
fn claude_code_post_tool_use_block_uses_decision() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::block("not allowed"),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolAfter),
    );
    assert_eq!(val["decision"], json!("block"));
    assert_eq!(val["reason"], json!("not allowed"));
}

#[test]
fn claude_code_pre_tool_use_approve_uses_hook_specific_output() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::approve(),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolBefore),
    );
    assert_eq!(
        val["hookSpecificOutput"]["hookEventName"],
        json!("PreToolUse")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecision"],
        json!("allow")
    );
    assert!(val.get("decision").is_none());
}

#[test]
fn pi_pre_tool_use_approve_uses_hook_specific_output() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::approve(),
        CallerKind::Pi,
        Some(HookEventEvent::ToolBefore),
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecision"],
        json!("allow")
    );
}

#[test]
fn claude_code_post_tool_use_approve_uses_empty_object() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let val = serialize_response_with_event(
        &HookResponse::approve(),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolAfter),
    );
    assert_eq!(val, json!({}));
}

#[test]
fn claude_code_pre_tool_use_modify_uses_hook_specific_output() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let new_input = json!({"command": "echo safe"});
    let val = serialize_response_with_event(
        &HookResponse::modify(new_input.clone()),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolBefore),
    );
    assert_eq!(
        val["hookSpecificOutput"]["hookEventName"],
        json!("PreToolUse")
    );
    assert_eq!(
        val["hookSpecificOutput"]["permissionDecision"],
        json!("allow")
    );
    assert_eq!(val["hookSpecificOutput"]["updatedInput"], new_input);
    assert!(val.get("decision").is_none());
}

#[test]
fn claude_code_post_tool_use_modify_uses_decision() {
    use crate::response::serialize_response_with_event;
    use crate::types::HookEventEvent;
    let new_input = json!({"command": "echo safe"});
    let val = serialize_response_with_event(
        &HookResponse::modify(new_input.clone()),
        CallerKind::ClaudeCode,
        Some(HookEventEvent::ToolAfter),
    );
    assert_eq!(val["decision"], json!("approve"));
    assert_eq!(val["tool_input"], new_input);
}

#[test]
fn claude_code_modify() {
    let new_input = json!({"command": "echo safe"});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::ClaudeCode,
    );
    assert_eq!(val["decision"], json!("approve"));
    assert_eq!(val["tool_input"], new_input);
}

#[test]
fn unknown_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Unknown);
    assert_eq!(val, json!({}));
}

#[test]
fn unknown_block() {
    let val = serialize_response(&HookResponse::block("denied"), &CallerKind::Unknown);
    assert_eq!(val["decision"], json!("block"));
    assert_eq!(val["reason"], json!("denied"));
}

#[test]
fn unknown_modify() {
    let new_input = json!({"x": 1});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::Unknown,
    );
    assert_eq!(val["decision"], json!("approve"));
    assert_eq!(val["tool_input"], new_input);
}

#[test]
fn cursor_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Cursor);
    assert_eq!(val["action"], json!("allow"));
}

#[test]
fn cursor_block() {
    let val = serialize_response(&HookResponse::block("too risky"), &CallerKind::Cursor);
    assert_eq!(val["action"], json!("deny"));
    assert_eq!(val["message"], json!("too risky"));
}

#[test]
fn cursor_modify() {
    let new_input = json!({"command": "echo safe"});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::Cursor,
    );
    assert_eq!(val["action"], json!("modify"));
    assert_eq!(val["args"], new_input);
}

#[test]
fn windsurf_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Windsurf);
    assert_eq!(val["allow"], json!(true));
}

#[test]
fn windsurf_block() {
    let val = serialize_response(
        &HookResponse::block("blocked by policy"),
        &CallerKind::Windsurf,
    );
    assert_eq!(val["allow"], json!(false));
    assert_eq!(val["reason"], json!("blocked by policy"));
}

#[test]
fn windsurf_modify() {
    let new_input = json!({"path": "/safe/dir"});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::Windsurf,
    );
    assert_eq!(val["allow"], json!(true));
    assert_eq!(val["modified_parameters"], new_input);
}

#[test]
fn cline_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Cline);
    assert_eq!(val, json!({"cancel": false, "approved": true}));
}

#[test]
fn cline_block() {
    let val = serialize_response(&HookResponse::block("cline blocked"), &CallerKind::Cline);
    assert_eq!(val["cancel"], json!(true));
    assert_eq!(val["errorMessage"], json!("cline blocked"));
    assert_eq!(val["approved"], json!(false));
    assert_eq!(val["reason"], json!("cline blocked"));
}

#[test]
fn cline_modify() {
    let new_input = json!({"command": "ls /safe"});
    let val = serialize_response(&HookResponse::modify(new_input.clone()), &CallerKind::Cline);
    assert_eq!(val["cancel"], json!(false));
    assert_eq!(val["overrideInput"], new_input);
    assert_eq!(val["approved"], json!(true));
    assert_eq!(val["modifiedInput"], new_input);
}

#[test]
fn amp_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Amp);
    assert_eq!(val["result"], json!("allow"));
}

#[test]
fn amp_block() {
    let val = serialize_response(&HookResponse::block("amp denied"), &CallerKind::Amp);
    assert_eq!(val["result"], json!("deny"));
    assert_eq!(val["reason"], json!("amp denied"));
}

#[test]
fn amp_modify() {
    let new_input = json!({"command": "echo ok"});
    let val = serialize_response(&HookResponse::modify(new_input.clone()), &CallerKind::Amp);
    assert_eq!(val["result"], json!("allow"));
    assert_eq!(val["modified"], new_input);
}

#[test]
fn gemini_cli_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::GeminiCli);
    assert_eq!(val["decision"], json!("allow"));
}

#[test]
fn gemini_cli_block() {
    let val = serialize_response(
        &HookResponse::block("secret detected"),
        &CallerKind::GeminiCli,
    );
    assert_eq!(val["decision"], json!("deny"));
    assert_eq!(val["reason"], json!("secret detected"));
}

#[test]
fn gemini_cli_modify() {
    let new_input = json!({"content": "safe content"});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::GeminiCli,
    );
    assert_eq!(val["decision"], json!("allow"));
    assert_eq!(val["tool_input"], new_input);
}

#[test]
fn hermes_approve() {
    let val = serialize_response(&HookResponse::approve(), &CallerKind::Hermes);
    assert_eq!(val, json!({}));
}

#[test]
fn hermes_block() {
    let val = serialize_response(
        &HookResponse::block("blocked by policy"),
        &CallerKind::Hermes,
    );
    assert_eq!(val["action"], json!("block"));
    assert_eq!(val["message"], json!("blocked by policy"));
}

#[test]
fn hermes_modify() {
    let new_input = json!({"command": "echo safe"});
    let val = serialize_response(
        &HookResponse::modify(new_input.clone()),
        &CallerKind::Hermes,
    );
    assert_eq!(val["action"], json!("modify"));
    assert_eq!(val["tool_input"], new_input);
}

// ---------------------------------------------------------------------------
// ContextResponse
// ---------------------------------------------------------------------------

#[test]
fn context_claude_code_family() {
    for caller in [CallerKind::ClaudeCode, CallerKind::Codex, CallerKind::Pi] {
        assert_eq!(
            serialize_response(&HookResponse::context("ctx"), &caller),
            json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "ctx"}})
        );
    }
}

#[test]
fn context_gemini_cli() {
    assert_eq!(
        serialize_response(&HookResponse::context("ctx"), &CallerKind::GeminiCli),
        json!({"hookSpecificOutput": {"hookEventName": "BeforeAgent", "additionalContext": "ctx"}})
    );
}

#[test]
fn context_hermes() {
    assert_eq!(
        serialize_response(&HookResponse::context("ctx"), &CallerKind::Hermes),
        json!({"context": "ctx"})
    );
}

#[test]
fn context_cline() {
    assert_eq!(
        serialize_response(&HookResponse::context("ctx"), &CallerKind::Cline),
        json!({"cancel": false, "contextModification": "ctx"})
    );
}

#[test]
fn context_falls_back_to_approve_without_prompt_injection() {
    for caller in [CallerKind::Cursor, CallerKind::Windsurf, CallerKind::Amp] {
        assert_eq!(
            serialize_response(&HookResponse::context("ctx"), &caller),
            serialize_response(&HookResponse::approve(), &caller)
        );
    }
}
