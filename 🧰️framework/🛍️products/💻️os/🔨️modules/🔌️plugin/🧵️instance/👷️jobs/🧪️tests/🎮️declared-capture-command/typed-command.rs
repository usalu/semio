//! 🎟️ The original typed command source, its tool qualification and its native wire keep every original owner through denial and cancellation, on the real native window app.
use super::fixture;
use semio_plugin_instance_jobs::jobs_components as tool_catalog;
use semio_framework_job::{Generation,OperationId,OriginalJobDecodeOwner,OriginalJobFixtureCaller,OriginalTurnFailure,StepContext,default_now_us};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand};

macro_rules! ready{($c:expr,$d:expr,$g:expr,$f:expr)=>{{let mut done=false;for _ in 0..4096{if event($c,$d,$g,$f){done=true;break}}assert!(done,"native admission never became ready within 4096 turns under the browser grant")}}}

fn caller()->OriginalJobFixtureCaller{let mut caller=OriginalJobFixtureCaller::admit(OperationId(1),Generation(1),RetainedCloneGrant{maximum_items:1<<26,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<29,maximum_depth:4096},default_now_us,u64::MAX,1<<26);caller.retain_dispatch().unwrap();caller}

fn retire_decoder(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){let g=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096};for _ in 0..4096{if decoder.terminal_is_empty(){return}caller.turn(g,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx).map(|_|()))).unwrap();}panic!("original decoder failed to retire")}

#[path="../../../../🎮️command/🎟️typed/🧪️tests/🦀️.rs"]
mod source;
#[path="../../../../🎮️command/🎟️typed/🎟️proof/🧪️tests/🦀️.rs"]
mod proof;
#[path="../../../../🎮️command/🎟️typed/📨️wire/🧪️tests/🦀️.rs"]
mod wire;
