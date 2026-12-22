//! 📎️ BIM application schema descriptor and app config: the choices a person makes for the drawing tools (types, location line, height), persisted locally per person and shared by every
//! window, so what is chosen while drawing in plan also applies in 3D and in section. Each window owns its own persisted view state.

/// 🧰️ The chosen value of one option of one tool.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct ToolOption {
    pub tool: String,
    pub option: String,
    pub value: String,
}

/// 🎚️ The app config of the BIM editor.
#[derive(semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_os_kernel::DslArtifact)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(layout = "lines")]
#[artifact(id = "s.bim.model.config", extension = "bimcfg")]
pub struct BimConfig {
    pub tool_options: Vec<ToolOption>,
}

impl BimConfig {
    /// 🧰️ The config with `value` chosen for `option` of `tool`; an empty value forgets the choice. The entries stay ordered by tool and option.
    pub fn choosing(&self, tool: &str, option: &str, value: &str) -> Self {
        let mut tool_options: Vec<ToolOption> = self.tool_options.iter().filter(|entry| entry.tool != tool || entry.option != option).cloned().collect();
        if !value.is_empty() {
            tool_options.push(ToolOption { tool: tool.to_string(), option: option.to_string(), value: value.to_string() });
        }
        tool_options.sort_by(|a, b| (&a.tool, &a.option).cmp(&(&b.tool, &b.option)));
        Self { tool_options }
    }

    /// 🧰️ Every choice as `tool.option` and value, the form the tools read.
    pub fn entries(&self) -> Vec<(String, String)> {
        self.tool_options.iter().map(|entry| (format!("{}.{}", entry.tool, entry.option), entry.value.clone())).collect()
    }
}

crate::bim_config_record! { config: BimConfig, diff: BimConfigDiff, mutation: BimConfigMutation, kind: "set-tool-options", schema: "bim.app.config", owner_path: "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", display: "Set BIM Tool Options", fields: { tool_options: Vec<ToolOption> } }

/// 📎️ Publishes the app-config facet and the shared-live presence facet.
pub fn app_schema_descriptor() -> semio_framework_schema_registry::AppSchemaDescriptor {
    semio_framework_schema_registry::AppSchemaDescriptor {
        id: "s.bim.model",
        config: semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🧬️schema/🦀️.rs"),
            typescript: include_str!("🧬️schema/🟦️.ts"),
            graphql: include_str!("🧬️schema/🔗️.graphql"),
            json_schema: include_str!("🧬️schema/🔣️.json"),
            proto: include_str!("🧬️schema/🛰️.proto"),
        },
        presence: semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../👥️presence/🧬️schema/🦀️.rs"),
            typescript: include_str!("../👥️presence/🧬️schema/🟦️.ts"),
            graphql: include_str!("../👥️presence/🧬️schema/🔗️.graphql"),
            json_schema: include_str!("../👥️presence/🧬️schema/🔣️.json"),
            proto: include_str!("../👥️presence/🧬️schema/🛰️.proto"),
        },
    }
}

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
