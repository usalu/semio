//! 🔢️ Narrow native law for the Flow publication and canvas receiver boundary.
use semio_os_flow_host_laws::*;
use neural_engine as neural;
use neural::{channel_output, Atom, Dictionary, EvalError, OperatorInfo as NeuronKindInfo, ChannelSpec as InputSpec, Value as NeuralValue, ColdRetire};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
use semio_framework_artifact_flow_flow::artifact::*;
use semio_os_flow_operators::catalogue::*;
use std::sync::Mutex;

include!("../🧰️fixture-session-operators-and-registry-host/📦️session-support.rs");
include!("../🧰️fixture-session-operators-and-registry-host/📦️registry-support.rs");
include!("../🔭️kind-infos-and-test-fixture-hosts/📦️host-support.rs");
include!("../🧩️variadic-merge-widget-add-and-wheel-laws/📦️merge-support.rs");
include!("../🔁️extension-bridge-and-chain-census-laws/📦️extension-support.rs");
include!("📡️numeric-law.rs");

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn math_oracle_output_reaches_native_canvas_preview() { assert_numeric_preview_transport(); }
