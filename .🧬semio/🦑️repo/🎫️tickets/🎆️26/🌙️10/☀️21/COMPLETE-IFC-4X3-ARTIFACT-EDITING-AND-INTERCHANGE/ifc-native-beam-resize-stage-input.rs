//! 🔖️ Fixed-size staged arguments for the registered rectangular beam command.
use super::beam_resize::{BeamResizeQuery, ACTION};
use super::beam_resize_command_input::{decode_revision, entity_id};
use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};
use semio_plugin::action_staging::StagedFormRequest;
use semio_ui_locale::Locale;

pub(super) struct BeamResizeStageInput<'a> {
    pub(super) query: BeamResizeQuery,
    pub(super) fields: [&'a DslValue; 3],
}

impl<'a> BeamResizeStageInput<'a> {
    pub(super) fn from_request(
        request: &'a StagedFormRequest,
        current_revision: [u8; 32],
        instance: u32,
        window: Option<&str>,
        locale: Locale,
    ) -> Result<Self, ValueError> {
        let token = &request.token;
        if token.action != ACTION || token.generation.len() > 20 || token.window.len() > 512 ||
            window.is_none_or(|value| value.len() > 512) || request.page.is_some() ||
            !request.context_matches(window, locale) {
            return Err(invalid("beam.stage-context"));
        }
        let DslValue::Object(fields) = &request.args else { return Err(invalid("beam.stage-arguments")) };
        if fields.len() != 4 { return Err(invalid("beam.stage-arguments")); }

        let [id, length, width, height] = ["entityId", "length", "width", "height"]
            .map(|name| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value));
        let entity_id = id.and_then(DslValue::as_str).and_then(entity_id).ok_or_else(|| invalid("beam.stage-id"))?;
        if decode_revision(&token.revision) != Some(current_revision) {
            return Err(invalid("beam.stage-stale"));
        }
        let [Some(length), Some(width), Some(height)] = [length, width, height] else {
            return Err(invalid("beam.stage-arguments"));
        };
        if [length, width, height].iter().any(|field| match field {
            DslValue::Null | DslValue::Number(_) => false,
            DslValue::String(text) => text.len() > 64,
            _ => true,
        }) {
            return Err(invalid("beam.stage-field-kind"));
        }
        Ok(Self {
            query: BeamResizeQuery { entity_id, expected_revision: current_revision, instance_id: instance },
            fields: [length, width, height],
        })
    }
}

fn invalid(code: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_plugin::action_staging::StagedFormToken;

    #[test]
    fn selected_beam_launch_uses_framework_revision_window_locale_and_instance() {
        let issued = [0xaa; 32];
        let mut request = StagedFormRequest {
            token: StagedFormToken {
                action: ACTION.into(), revision: "aa".repeat(32), window: "ifc-inspector".into(), generation: "1".into(),
            },
            args: semio_framework_pack_json::to_dsl_value(&serde_json::json!({
                "entityId": "41", "length": null, "width": null, "height": null
            })),
            locale: Locale::En, page: None,
        };
        fn open<'a>(
            request: &'a StagedFormRequest, revision: [u8; 32], window: Option<&str>, locale: Locale,
        ) -> Result<BeamResizeStageInput<'a>, ValueError> {
            BeamResizeStageInput::from_request(request, revision, 7, window, locale)
        }
        let stage = open(&request, issued, Some("ifc-inspector"), Locale::En).unwrap();
        assert_eq!(stage.query.entity_id, 41);
        assert_eq!(stage.query.instance_id, 7);
        assert_eq!(stage.query.expected_revision, issued);
        assert!(stage.fields.iter().all(|field| matches!(field, DslValue::Null)));
        assert!(open(&request, [0xbb; 32], Some("ifc-inspector"), Locale::En).is_err());
        assert!(open(&request, issued, Some("other-window"), Locale::En).is_err());
        assert!(open(&request, issued, Some("ifc-inspector"), Locale::De).is_err());

        request.args = semio_framework_pack_json::to_dsl_value(&serde_json::json!({
            "entityId": "41", "length": null, "width": ["0.5"], "height": null
        }));
        assert!(open(&request, issued, Some("ifc-inspector"), Locale::En).is_err());
    }
}
