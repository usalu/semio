/** 🧾️ Defines the source markers required when staging direct component builds. */
const evaluationCapacity = [
  ["⏱️evaluation-jobs-and-cancellation/🦀️.rs", /retained\.reply_released && retained\.close_fields_terminal/],
  ["🕸️wasm/📥️request/🦀️.rs", /jobs\.admission_capacity/],
  ["🎫️evaluate-request-admission-and-drive/🦀️.rs", /jobs\.admission_capacity/],
  ["🎫️evaluate-request-admission-and-drive/🦀️.rs", /pub fn evaluate_step_envelope_cold[^\n]+\{\s*if cx\.should_yield\(\)/],
] as const;
export const components = {
  flow: {
    base: "semio_hub_flow_component",
    pluginId: "flow",
    workspaceManifest: "🌎️hub/Cargo.toml",
    required: [],
  },
  requester: {
    base: "semio_hub_procedural_component",
    pluginId: "procedural",
    workspaceManifest: "🌎️hub/Cargo.toml",
    required: [
      ["🧵️instance/🔌️plugin-app-impl/🦀️.rs", /resolve_ready\(std::pin::pin!\(InstanceExtensions::drive_turn/],
      ["🧵️instance/🔌️plugin-app-impl/🦀️.rs", /resolve_ready\(std::pin::pin!\(self\.typed_ctx\(\)\.advance_typed_operation_publication_turn/],
      ["📤️publication/📡️invocation/🦀️.rs", /\("roundUnits"\.into\(\),\s*V::uint\(4096\)\)/],
      ["📤️publication/📡️invocation/🧾️request-work/🦀️.rs", /20\s*=>\s*Some\(",\\"roundUnits\\":4096\}"\)/],
      ["🌊️flow/🖥️host/🚦️eval-status/🦀️.rs", /FlowHost::from_host_snapshot_with_cache\(snapshot, session\.neural_cache\(\)\)/],
      ["🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs", /flow_host_with_session\(host_snapshot\.clone\(\), session, grant\)/],
      ["🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs", /flow_host_with_session\(host_snapshot\.clone\(\), session, grant\)/],
      ["🧰️operator-registration/🦀️.rs", /deconstruct_geometry_with_kernel/],
    ],
  },
  brep: {
    base: "semio_s_plugin_flow_brep_component",
    pluginId: "flow-extension-brep",
    workspaceManifest: "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml",
    required: [
      ["📐️brep/📐️tessellate/🦀️.rs", /session\.release_tessellation_step/],
      ["🌊️session/🧭️admission/🦀️.rs", /if release_source\s*\{\s*registry\.source_cancellation\s*=\s*None/],
      ["🎫️evaluate-request-admission-and-drive/🦀️.rs", /request_admission/],
      ["🥽️mesh/🧰️mesh-operator-io/🦀️.rs", /fn tessellation_slice/],
      ["🌊️session/📤️mesh-export/🦀️.rs", /NativeMeshExport/],
      ...evaluationCapacity,
    ],
  },
  math: {
    base: "semio_s_plugin_flow_math_component",
    pluginId: "flow-extension-math",
    workspaceManifest: "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.toml",
    required: evaluationCapacity,
  },
} as const;
