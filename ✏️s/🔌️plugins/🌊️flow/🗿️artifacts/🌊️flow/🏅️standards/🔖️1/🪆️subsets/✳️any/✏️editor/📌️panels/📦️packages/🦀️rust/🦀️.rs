//! 📌️ The inspection panel and the context menu of the flow editor, below the app that mounts them.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as dsl;

pub use semio_s_artifact_flow_flow_mutations::{FlowMutation, FlowSnapshot};
pub use semio_s_artifact_flow_flow_schema::{FLOW_DOCUMENT_SCHEMA, FlowWorkingScene};

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod flow {
        use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
        use semio_plugin::{NoConfig, NoConfigMutation};
        use crate::editor::flow::terminology::{flow_play_labels, FlowPlayLabels};
        use crate::editor::flow::editor_vocabulary::{flow_graph_edge_target_id, flow_graph_node_target_id, flow_graph_selection_domains, FLOW_GRAPH_EDGE_TARGET_PREFIX, FLOW_GRAPH_NODE_TARGET_PREFIX, FLOW_GRAPH_OPERATION_RAW_BYTES, FLOW_INTERACTION_GRAPH, FLOW_PLAY_APP_ID, FLOW_PLAY_WINDOW_MAIN, FLOW_STORE_MAX_MUTATION_ITEMS, FLOW_STORE_MAX_SCENE_ITEMS, FLOW_STORE_MAX_TEXT_BYTES};
        use crate::{FlowMutation, FlowSnapshot, FlowWorkingScene, FLOW_DOCUMENT_SCHEMA};
        use flow::{FlowEvalSession, FlowHost, FLOW_LOD_MODE_AUTOMATIC};
        use semio_framework_artifact_flow_flow::{CameraJson, Widget};
        use semio_os_infinite_directed_presentation::DagDrawLod;
        use semio_plugin::app::{ChildEmitPreparation, InteractionView};
        use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
        use semio_plugin::ActionArgDef;
        use semio_plugin::ArgSchema;
        use semio_plugin::ActionArgOption;
        use semio_plugin::ActionDefinition;
        use semio_plugin::ActionKind;
        use semio_plugin::AppActionRegistry;
        use semio_plugin::AppDefinition;
        use semio_plugin::ArtifactEditor;
        use semio_plugin::ArtifactView;
        use semio_plugin::CommandDefinition;
        use semio_plugin::ConfigView;
        use semio_plugin::ContextMenuItemSpec;
        use semio_plugin::ContextMenuRequest;
        use {semio_framework_artifact_reference::Dialect};
        use semio_plugin::DomainTopology;
        use semio_plugin::DraftView;
        use semio_plugin::Editor;
        use semio_plugin::Effect;
        use semio_plugin::Emit;
        use semio_plugin::Fault;
        use semio_plugin::GranularityDefinition;
        use semio_plugin::HierarchyProvider;
        use semio_plugin::HoverSpec;
        use semio_plugin::InteractionDefinition;
        use semio_plugin::InteractionRef;
        use semio_plugin::InteractionTopology;
        use semio_ui_locale::Label;
        use semio_ui_locale::LocalizedLabel;
        use semio_plugin::MergeMode;
        use semio_plugin::NoDraft;
        use semio_plugin::NoDraftMutation;
        use semio_plugin::SelectionMethod;
        use semio_plugin::SelectionMode;
        use semio_plugin::SelectionSpec;
        use semio_plugin::TopologyNode;
        use semio_plugin::WindowMeasure;
        use semio_framework::kernel::UiDirtyScope;
        use semio_s_artifact_stdio_semio_flow::schema::mutations::{insert_edge, insert_node, SemioFlowMutation};
        use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, PortRef, SemioFlowSnapshot};
        use std::collections::HashMap;
        use std::sync::Arc;
        use semio_framework_2d_compute::EngineHandles;
        use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

        pub use semio_s_artifact_flow_flow_inferences::editor::flow::calls;
        pub use semio_s_artifact_flow_flow_inferences::editor::flow::cluster_ports;
        pub use semio_s_artifact_flow_flow_inferences::editor::flow::editor_vocabulary;
        pub use semio_s_artifact_flow_flow_inferences::editor::flow::terminology;
        #[path = "."]
        pub mod commands {
            pub use semio_s_artifact_flow_flow_mutations::editor::flow::commands::patch_flow_widgets;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        pub use semio_s_artifact_flow_flow_editor_leaves::editor::flow::modes::edit::windows::main::*;
                        pub use semio_s_artifact_flow_flow_config::editor::flow::modes::edit::windows::main::config;
                    }
                }
            }
        }
        #[path = "../../../🙈️internal-actions-and-context-menu/🦀️.rs"]
        pub mod internal_actions_and_context_menu;
        #[path = "."]
        pub mod panels {
            #[path = "../../../📌️panels/🔍️inspection/🦀️.rs"]
            pub mod inspection;
        }
    }
}
