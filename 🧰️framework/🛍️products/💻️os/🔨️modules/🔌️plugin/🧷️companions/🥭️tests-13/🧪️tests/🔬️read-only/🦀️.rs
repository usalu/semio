//! ⏯️ Exercises the actual read-only Tool Run and its paid Source lifecycle.
use semio_framework::ViewModel;
use semio_framework_tool_run::ToolRunState;
use semio_framework_value::DslValue;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_views::tool_run_contract::FRAMEWORK_TOOL_RUN_BODY_KEY;
use semio_plugin_tests_06::tool_run_support_1::{ToyApp,ToyFixtureCaller,close,fixture,number,pump_until,run_action,start,text,tool_run_action,toy_app,toy_fixture_caller_policy};
use serde_json::Value;

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧪️tests/🔬️tool-run-part-1/🧰️read-only-support/🦀️.rs"));
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧪️tests/🔬️tool-run-part-1/🔢️action-arg-carriers-and-read-only-runs/🧪️read-only/🦀️.rs"));
