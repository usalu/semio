# Trinity split and native lock blocker

Read-only inspection 2026-12-30. No lock retry, build, or product edits. The existing lock failure is documented in native-land-post-lock-audit.md.

## Workspace transition

The live uncommitted diff adds both editor/🧩️support/📦️packages/🦀️rust and viewer/📦️packages/🦀️rust as explicit members of Rewriting Cargo.toml, and adds matching path dependencies to editor/📦️packages/🦀️rust/Cargo.toml. Both resolved Cargo.toml files are absent, as are both package directories. The viewer path is a second independent missing package after support. Workspace and editor entry were last modified 16:39:47 UTC; editor Cargo manifest 16:30:21 UTC. Timestamps alone do not identify an active author. The claim list reported no live claims, and sessions do not attribute an author to these files.

The editor crate source replaces direct mounts of window_config, document, examples, expression_editor, rule_gestures, outcome, preview, apply, commands::preview_controls, and commands::rule_edits with re-exports from editor-support. It also imports TrinityRewritingCommand from that crate. The retained files for these mounts still exist, but the command type is absent from every current Trinity Rust file scanned. The uncommitted diff of editor/🦀️.rs removes its approximately 200-line enum and OpText and OpBinary implementations and replaces them with the support re-export. Historical source is evidence of the prior implementation, not evidence that the author intended its unchanged restoration into the new boundary.

The former viewer mount was also removed and replaced with the viewer crate re-export. The original component, messages, rule_views, rule_text, rule_canvas and modes/view/window rule sources still exist. Current viewer Rust tree contains 13 files. It references local viewer modules, schema layout/model/mutations/rule/rule_graph_slots/snapshot, content and binary IO. Its external named crates are: `semio_framework`, `semio_framework_2d_compute`, `semio_framework_artifact_reference`, `semio_framework_async_macros`, `semio_framework_composition_admission`, `semio_framework_value`, `semio_os_kernel`, `semio_plugin`, `semio_s_artifact_stdio_semio_graph_member`, `semio_s_trinity_rewriting_expression`, `semio_ui_locale`, `semio_ui_scene`. These are source-token observations including tests, not a Cargo-resolved closure.

## Support source dependency map

The following inventory scans all Rust files under each intended mount, including tests and descendants that may not be compiled by the candidate root. It is an overapproximation, not a replacement for Rust name resolution or a complete list of aliases.

### 🪟️window/🎚️config (12 files)

Internal references: `crate::editor::rewriting`, `crate::editor::rewriting::commands::set_lod_mode::set_lod_mode`, `crate::editor::rewriting::commands::set_viewport::set_viewport`, `crate::editor::rewriting::ids`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_BODY_BEFORE`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_WINDOW_AFTER`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_WINDOW_BEFORE`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_WINDOW_LHS`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_WINDOW_RHS`, `crate::editor::rewriting::window_config`, `crate::editor::rewriting::window_config::RewritingWindowConfig`, `crate::editor::rewriting::window_config::mutations`, `crate::standards::v1::subsets::any::schema::model`, `crate::standards::v1::subsets::any::schema::mutations`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_format`, `semio_framework_async_macros`, `semio_framework_diagnostic`, `semio_framework_dsl_record`, `semio_framework_dsl_record_derive`, `semio_framework_pack_json`, `semio_framework_value`, `semio_os_kernel`, `semio_os_store_test_support`, `semio_plugin`, `semio_s_artifact_trinity_jack`, `semio_ui_locale`.

### 📄️document (1 files)

Internal references: `crate::standards::v1::subsets::any::content::empty_rule_state`, `crate::standards::v1::subsets::any::schema::model`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_framework_async`, `semio_plugin`, `semio_s_artifact_trinity_jack`.

### 📚️examples (3 files)

Internal references: `crate::editor::rewriting::document::default_rule_state`, `crate::examples::oscillating::ID`, `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_framework_async_macros`, `semio_plugin`, `semio_ui_locale`.

### 🧮️expression-editor (2 files)

Internal references: `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::test_support`.

External named crates: `semio_framework_pack_json`, `semio_s_artifact_stdio_semio_graph`, `semio_s_artifact_stdio_semio_value_model`, `semio_s_trinity_rewriting_expression`.

### ✋️rule-gestures (2 files)

Internal references: `crate::editor::rewriting::commands::rule_edits::strategy_with`, `crate::editor::rewriting::messages::Message`, `crate::editor::rewriting::rule_views`, `crate::standards::v1::subsets::any::schema::model`, `crate::standards::v1::subsets::any::schema::mutations`, `crate::standards::v1::subsets::any::schema::operations`, `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::snapshot`, `crate::standards::v1::subsets::any::schema::test_support`.

External named crates: none found.

### 🚦️outcome (1 files)

Internal references: `crate::editor::rewriting::messages::Message`, `crate::editor::rewriting::preview`.

External named crates: `semio_plugin`, `semio_s_trinity_port_graph_rewriting`.

### 🏃️preview (7 files)

Internal references: `crate::editor::rewriting::TrinityRewritingCommand`, `crate::editor::rewriting::apply::graph_leaves`, `crate::editor::rewriting::commands::preview_controls`, `crate::editor::rewriting::commands::preview_controls::ready`, `crate::editor::rewriting::examples`, `crate::editor::rewriting::examples::all`, `crate::editor::rewriting::examples::growing_rule`, `crate::editor::rewriting::expression_editor::Draft`, `crate::editor::rewriting::expression_editor::Draft::of`, `crate::editor::rewriting::ids`, `crate::editor::rewriting::ids::TRINITY_REWRITING_PREVIEW_TOOL`, `crate::editor::rewriting::messages::Message`, `crate::editor::rewriting::messages::Message::Step`, `crate::editor::rewriting::preview::job::TURN_FUEL`, `crate::editor::rewriting::rule_gestures::set_condition`, `crate::standards::v1::subsets::any::content::read`, `crate::standards::v1::subsets::any::schema::operations`, `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_framework_async`, `semio_framework_graph_manifest`, `semio_framework_job`, `semio_framework_job_publication`, `semio_framework_tool_run`, `semio_framework_value`, `semio_plugin`, `semio_s_artifact_stdio_semio_base`, `semio_s_artifact_stdio_semio_graph`, `semio_s_artifact_stdio_semio_value_model`, `semio_s_artifact_trinity_rewriting_inferences`, `semio_s_artifact_trinity_rewriting_layout`, `semio_s_trinity_port_graph_rewriting`, `semio_ui_locale`.

### 🏁️apply (2 files)

Internal references: `crate::editor::rewriting::examples`, `crate::editor::rewriting::preview`, `crate::editor::rewriting::rule_gestures::fresh_variable`, `crate::standards::v1::subsets::any::content::admit`, `crate::standards::v1::subsets::any::schema::model`, `crate::standards::v1::subsets::any::schema::mutations`, `crate::standards::v1::subsets::any::schema::operations`, `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::test_support`.

External named crates: `semio_s_artifact_stdio_semio_base`, `semio_s_artifact_stdio_semio_graph`, `semio_s_artifact_stdio_semio_value_model`, `semio_s_trinity_port_graph_rewriting`.

### 🎮️commands/👁️preview-controls (1 files)

Internal references: `crate::editor::rewriting::TrinityRewritingCommand`, `crate::editor::rewriting::apply::graph_leaves`, `crate::editor::rewriting::apply::graph_leaves_fitting`, `crate::editor::rewriting::commands::rule_edits::parameter_value`, `crate::editor::rewriting::commands::rule_edits::refused`, `crate::editor::rewriting::expression_editor`, `crate::editor::rewriting::messages::Message`, `crate::editor::rewriting::outcome::diagnostic_words`, `crate::editor::rewriting::outcome::outcome_words`, `crate::editor::rewriting::preview::PreviewRequest`, `crate::editor::rewriting::preview::PreviewSession::new`, `crate::editor::rewriting::preview::PreviewStore`, `crate::editor::rewriting::preview::owner::RewritingInstanceOwner`, `crate::editor::rewriting::preview::run::refresh_request`, `crate::editor::rewriting::rule_gestures`, `crate::standards::v1::subsets::any::content`, `crate::standards::v1::subsets::any::content::admit`, `crate::standards::v1::subsets::any::schema::mutations`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_plugin`, `semio_s_artifact_stdio_semio_graph`, `semio_s_artifact_trinity_jack`, `semio_s_artifact_trinity_jack_semio_content`, `semio_s_trinity_port_graph_rewriting`, `semio_ui_locale`.

### 🎮️commands/🧾️rule-edits (1 files)

Internal references: `crate::editor::rewriting::TrinityRewritingCommand`, `crate::editor::rewriting::apply::rule_from_selection`, `crate::editor::rewriting::messages::Message`, `crate::editor::rewriting::rule_gestures`, `crate::editor::rewriting::rule_views`, `crate::standards::v1::subsets::any::content::read`, `crate::standards::v1::subsets::any::schema::mutations`, `crate::standards::v1::subsets::any::schema::rule`, `crate::standards::v1::subsets::any::schema::snapshot`.

External named crates: `semio_framework_graph_manifest`, `semio_plugin`, `semio_ui_locale`.

The support root needs the schema/operations/model/inferences/layout and viewer projections used by those source paths, and its own actual command type. The support cluster has mutual references among preview, apply, gestures, outcome, and command handlers. Editor-retained code also consumes functions across the new boundary; Rust visibility, module configuration and feature/test ownership must be checked against actual compiler diagnostics. The former command definition's removal and absence of an authored destination make the chosen owner and exact current implementation unresolved. A tiny ticket-only package which copies historical code or substitutes stubs would not establish source identity, actual relative module paths, workspace membership, cross-crate visibility or runtime preservation. No candidate was created.

## Validation owner and next step

Native stage lock is the declared repository owner for regenerating locks in the stage overlay over path-dependent workspaces; it reports per workspace and stages nothing on cancellation. Its native implementation is 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/command.rs. Its test command.rs:79–104 verifies workspace member changes and Cargo update followed by metadata against overlay without changing the live lock. This does not resolve an absent path package and metadata cannot prove its exported APIs or behavior.

The transition owner must supply both real crate manifests and roots, the definitive command source, exact dependencies/features and visibility, then run bounded repository Cargo metadata and compile/tests on the actual resulting source cut. Only then can the lock owner retry normally, followed by land gates and runtime preservation evidence. No peer edit, lock retry or compile was initiated by this investigation.
