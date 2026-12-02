use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::content_blocks::{ContentBlock, ImageBlock, ImageSource, TextBlock};
use super::control::{ControlRequest, ControlResponse};
use super::message_types::{MessageContent, UserMessage};

/// Top-level enum for all possible Claude input messages.
///
/// Keep variants unboxed so pattern matches and constructors stay ergonomic.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClaudeInput {
    /// User message input
    User(UserMessage),

    /// Control request (for initialization handshake)
    ControlRequest(ControlRequest),

    /// Control response (for tool permission responses)
    ControlResponse(ControlResponse),

    /// Raw JSON for untyped messages
    #[serde(untagged)]
    Raw(Value),
}

impl ClaudeInput {
    /// Create a simple text user message
    pub fn user_message(text: impl Into<String>, session_id: Uuid) -> Self {
        Self::text_user_message(text, Some(session_id))
    }

    /// Create a simple text user message associated with the current CLI
    /// process session.
    pub fn user_message_without_session(text: impl Into<String>) -> Self {
        Self::text_user_message(text, None)
    }

    fn text_user_message(text: impl Into<String>, session_id: Option<Uuid>) -> Self {
        ClaudeInput::User(UserMessage {
            message: MessageContent {
                role: super::MessageRole::User,
                content: vec![ContentBlock::Text(TextBlock {
                    text: text.into(),
                    citations: Vec::new(),
                })],
            },
            session_id,
            parent_tool_use_id: None,
            uuid: None,
            timestamp: None,
            tool_use_result: None,
            agent_id: None,
            subagent_type: None,
            task_description: None,
            origin: None,
            priority: None,
            is_synthetic: None,
            should_query: None,
            is_meta: None,
            is_visible_in_transcript_only: None,
            is_virtual: None,
            is_compact_summary: None,
            summarize_metadata: None,
            mcp_meta: None,
            tool_result_meta: None,
            source_tool_use_id: None,
            source_tool_assistant_uuid: None,
            image_paste_ids: None,
            client_platform: None,
            client_content_width: None,
            inbound_origin: None,
            keeps_request_id: None,
            is_replay: None,
            file_attachments: None,
            seeded_summon: None,
            refusal_retry: None,
            local_command_run: None,
            client_composed: None,
            text_not_typed: None,
            initiator: None,
            pasted_content: None,
            historical: None,
            server_received_wall_ms: None,
            refused_message_id: None,
            requeue_if_interrupted_within_ms: None,
            ultrathink_typed: None,
            tool_states: None,
            plugin_prompt: None,
            retracted_message_uuids: None,
            result_ends_in_waiting_note: None,
            wakeup_source: None,
            wakeup_prompt: None,
        })
    }

    /// Create a user message with content blocks
    pub fn user_message_blocks(blocks: Vec<ContentBlock>, session_id: Uuid) -> Self {
        ClaudeInput::User(UserMessage {
            message: MessageContent {
                role: super::MessageRole::User,
                content: blocks,
            },
            session_id: Some(session_id),
            parent_tool_use_id: None,
            uuid: None,
            timestamp: None,
            tool_use_result: None,
            agent_id: None,
            subagent_type: None,
            task_description: None,
            origin: None,
            priority: None,
            is_synthetic: None,
            should_query: None,
            is_meta: None,
            is_visible_in_transcript_only: None,
            is_virtual: None,
            is_compact_summary: None,
            summarize_metadata: None,
            mcp_meta: None,
            tool_result_meta: None,
            source_tool_use_id: None,
            source_tool_assistant_uuid: None,
            image_paste_ids: None,
            client_platform: None,
            client_content_width: None,
            inbound_origin: None,
            keeps_request_id: None,
            is_replay: None,
            file_attachments: None,
            seeded_summon: None,
            refusal_retry: None,
            local_command_run: None,
            client_composed: None,
            text_not_typed: None,
            initiator: None,
            pasted_content: None,
            historical: None,
            server_received_wall_ms: None,
            refused_message_id: None,
            requeue_if_interrupted_within_ms: None,
            ultrathink_typed: None,
            tool_states: None,
            plugin_prompt: None,
            retracted_message_uuids: None,
            result_ends_in_waiting_note: None,
            wakeup_source: None,
            wakeup_prompt: None,
        })
    }

    /// Create an interrupt control request.
    ///
    /// Serializes to the `control_request` envelope the CLI requires:
    /// `{"type":"control_request","request_id":...,"request":{"subtype":"interrupt"}}`,
    /// telling Claude to stop its current response and return control
    /// without killing the session. The CLI acknowledges with a
    /// `control_response` carrying the same `request_id`.
    ///
    /// `request_id` must be unique per request; the clients generate
    /// `interrupt-<uuid>` ids.
    pub fn interrupt(request_id: impl Into<String>) -> Self {
        ClaudeInput::ControlRequest(ControlRequest {
            request_id: request_id.into(),
            request: super::ControlRequestPayload::Interrupt,
        })
    }

    /// Create an `apply_flag_settings` control request, e.g. to change the
    /// session's effort level or toggle ultracode mid-session.
    ///
    /// Serializes to
    /// `{"type":"control_request","request_id":...,"request":{"subtype":"apply_flag_settings","settings":{...}}}`.
    /// The CLI answers with a `control_response` carrying the same
    /// `request_id`. The clients generate `apply-flag-settings-<uuid>` ids.
    pub fn apply_flag_settings(
        request_id: impl Into<String>,
        settings: super::ApplyFlagSettingsRequest,
    ) -> Self {
        ClaudeInput::ControlRequest(ControlRequest {
            request_id: request_id.into(),
            request: super::ControlRequestPayload::ApplyFlagSettings(settings),
        })
    }

    /// Create a `set_permission_mode` control request.
    pub fn set_permission_mode(
        request_id: impl Into<String>,
        mode: super::PermissionModeName,
    ) -> Self {
        Self::control_request(
            request_id,
            super::ControlRequestPayload::SetPermissionMode(super::SetPermissionModeRequest {
                mode,
            }),
        )
    }

    /// Create a `set_model` control request. `None` resets to the session's
    /// default model.
    pub fn set_model(request_id: impl Into<String>, model: Option<String>) -> Self {
        Self::control_request(
            request_id,
            super::ControlRequestPayload::SetModel(super::SetModelRequest { model }),
        )
    }

    /// Create a `get_settings` control request.
    pub fn get_settings(request_id: impl Into<String>) -> Self {
        Self::control_request(request_id, super::ControlRequestPayload::GetSettings)
    }

    fn control_request(
        request_id: impl Into<String>,
        request: super::ControlRequestPayload,
    ) -> Self {
        ClaudeInput::ControlRequest(ControlRequest {
            request_id: request_id.into(),
            request,
        })
    }

    /// Create a user message with an image and optional text
    /// Only supports JPEG, PNG, GIF, and WebP media types
    pub fn user_message_with_image(
        image_data: String,
        media_type: super::MediaType,
        text: Option<String>,
        session_id: Uuid,
    ) -> Result<Self, String> {
        // Validate media type
        match &media_type {
            super::MediaType::Jpeg
            | super::MediaType::Png
            | super::MediaType::Gif
            | super::MediaType::Webp => {}
            other => {
                return Err(format!(
                    "Invalid media type '{}'. Only JPEG, PNG, GIF, and WebP are supported.",
                    other
                ));
            }
        }

        let mut blocks = vec![ContentBlock::Image(ImageBlock {
            source: ImageSource {
                source_type: super::ImageSourceType::Base64,
                media_type,
                data: image_data,
            },
        })];

        if let Some(text_content) = text {
            blocks.push(ContentBlock::Text(TextBlock {
                text: text_content,
                citations: Vec::new(),
            }));
        }

        Ok(Self::user_message_blocks(blocks, session_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interrupt_serializes_to_control_request_envelope() {
        let input = ClaudeInput::interrupt("interrupt-abc");
        assert_eq!(
            serde_json::to_value(&input).unwrap(),
            serde_json::json!({
                "type": "control_request",
                "request_id": "interrupt-abc",
                "request": {"subtype": "interrupt"}
            })
        );
    }

    #[test]
    fn test_serialize_user_message() {
        let session_uuid = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let input = ClaudeInput::user_message("Hello, Claude!", session_uuid);
        let json = serde_json::to_string(&input).unwrap();
        assert!(json.contains("\"type\":\"user\""));
        assert!(json.contains("\"role\":\"user\""));
        assert!(json.contains("\"text\":\"Hello, Claude!\""));
        assert!(json.contains("550e8400-e29b-41d4-a716-446655440000"));
    }

    #[test]
    fn test_serialize_user_message_without_session() {
        let input = ClaudeInput::user_message_without_session("Hello, Claude!");
        let json = serde_json::to_string(&input).unwrap();
        assert!(json.contains("\"type\":\"user\""));
        assert!(!json.contains("session_id"));
    }
}
