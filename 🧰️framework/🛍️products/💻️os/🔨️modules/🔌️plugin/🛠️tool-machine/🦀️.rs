//! 🛠️ OS runtime of the framework's continuous tools (design §13 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING), window
//! transient, ephemeral, local-only, never history:
//! - 🎚️ continuous controls (§13.1): every dispatch whose args carry a `gesture` rides the dispatching window's press in the
//!   instance's [`ScrubLedger`]; a tick publishes nothing, the release publishes ONE edit, every host abort leaves zero trace.
//!   Apps supply only the ABSOLUTE leaves of a value: their verb's `Emit::mutations`, and the owned children's share
//!   (`Emit::child_emits`, design §12) — ONE press commits ONE transaction stamped on every member it touched.
//! - ⌨️ typing (§13.2): every live typing delivery (args carry a `typing` buffer) folds its leaves into the window's run in
//!   the [`TypingLedger`] through the app's typing algebra (`ArtifactApp::original_typing_fold`); the run commits as ONE edit on idle,
//!   a caret jump, blur, page hide, Enter, an explicit apply or any other verb, and aborts only on a conflicting base or a
//!   frozen document.
//!
//! - 🎛️ the config lanes of a press (§20.1): a tick's app-config and window-config mutations ride the same press as its
//!   document leaves ([`PressLeaf`]), rendered over the committed config and never published; the release publishes them
//!   as ONE config edit in the very ledger step that commits the document leaves, a host abort drops them with zero
//!   trace; config edits are never history rows.
//!
//! - 🖐️ gestures (§5, §22.10): every window owns ONE gesture slot in the instance's [`GestureLedger`]. A dispatch drives its
//!   window's streamed tool against a copy of the slot ([`GestureSlot::drive`]); the slot follows only when the dispatch
//!   publishes. Host facts end a window's gesture here, never in an editor: a blur `blur`, a lost pointer capture
//!   `captureLost`, a utility switch or a closing window `retired`, a moved base `baseMoved` (a gesture pinned to a revision),
//!   and an opened history edit `frozen` for every window — zero trace each time.
//!
//! Every render seam reads the committed document (and config) overlaid with every open press's, gesture's and run's
//! provisional leaves; every committed transaction is published stamped with its `TransactionRef`. Domain-neutral machines:
//! `semio_framework_tool_machine` (`ScrubMachine`, `TypingMachine`, `ChartGesture`).

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_app::ArtifactApp;
#[cfg(test)]
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
#[cfg(test)]
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobFactory;
use pack::snapshot::ArtifactPack;
use std::collections::BTreeMap;
use semio_plugin_window_config::WindowConfigSnapshot;
use semio_plugin_decl_emission::{ChildEmit, Emit, HostEvent, ProvisionalChildLeaf, TransactionPhase};
use semio_framework_value::{DslValue, ValueError};
use semio_framework::{Fault, FaultFrom};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework::kernel::{HybridLogicalTimestamp, InvocationResult};
use store::{ColdMutation, Mutation, MutationDiff};
use semio_plugin_decl_views::{NoConfig, NoConfigMutation};
use protocol::{OpBinary, OpText};
#[cfg(test)]
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retained_clone::RetainedCloneGrant;
#[cfg(test)]
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
#[cfg(any(test, feature = "artifact-app-testing"))]
use serde_json::Value;
use semio_plugin_window_config::WindowConfigMutation;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_window_config::WindowConfigOwner;
use semio_ui_contract::*;
use semio_framework_value_original_aliases::OriginalAliasBatch as ToolOriginalAliasBatch;
use semio_framework_tool_machine::{GestureHostEvent, GestureLedger, OriginalToolLedgerSource, ScrubLedger, ScrubPhase, ToolAbortReason, ToolStep, TypingLedger};
use std::sync::Arc;
#[path="🖐️gesture/🎟️issuer/🦀️.rs"]
pub mod gesture_issuer;
use crate::gesture_issuer::GestureOperation;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🧮️ Folds the provisional `leaf` onto `running` (else `committed`) and answers whether it applied (a leaf its base refuses
/// is skipped); the displaced intermediate joins `displaced`, which the caller retires through its store, never plainly.
fn fold_leaf<P: Clone, M: Mutation<P>+protocol::ColdMutation<P>>(committed: &Arc<P>, running: &mut Option<Arc<P>>, displaced: &mut Vec<Arc<P>>, leaf: &M) -> bool {
    let base: &P = running.as_deref().unwrap_or(committed.as_ref());
    let outcome = leaf.diff(base);
    let applicable = outcome.is_applicable(protocol::MergePolicy::default());
    let (diff, _) = outcome.into_parts();
    let applied = applicable.then(|| protocol::apply_diff_cold(&diff, base));
    MutationDiff::retire_cold(diff);
    match applied {
        Some(Ok(next)) => {
            displaced.extend(running.replace(Arc::new(next)));
            true
        }
        _ => false,
    }
}

//#region 🔖️Tag
/// 🏷️ One continuous-control dispatch as its operation carries it to publication: the dispatching window, the tool
/// `<appId>#<verb>` and where the dispatch sits in its press.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct ScrubTag {
    pub window: String,
    pub tool: String,
    pub phase: ScrubPhase,
}

/// ⌨️ One live typing delivery as its operation carries it to publication: the typing window, the tool `<appId>#<verb>` and
/// the buffer typed into.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct TypingTag {
    pub window: String,
    pub tool: String,
    pub buffer: String,
}

/// 🚪️ What an admitted operation carries to its publication: a press of a continuous control or a typed edit.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum ToolTag {
    Scrub(ScrubTag),
    Typing(TypingTag),
}

/// 🚦️ How `dispatch_action` proceeds once it read the tool arguments: a plain dispatch, a press or typed edit whose operation
/// carries the tag, or a dispatch the tool runtime settled itself (a host abort, a commit signal, a frozen edit).
#[doc(hidden)]
pub enum ToolDispatch {
    Plain,
    Tagged(ToolTag),
    Settled(Result<InvocationResult, Fault>),
}

/// 📤️ What one gesture dispatch publishes: its committed transaction as ONE edit stamped with the ref — plainly when the
/// dispatch carries no admission (`authoring_seed` empty: a render or test view without command authority) — or nothing.
pub fn gesture_emit<Mutation, ConfigMutation, DraftMutation>(committed: Option<(protocol::TransactionRef, Vec<Mutation>)>, authoring_seed: &str) -> Emit<Mutation, ConfigMutation, DraftMutation> {
    match committed {
        Some((transaction, mutations)) if !authoring_seed.is_empty() => Emit::commit_transaction(transaction, mutations),
        Some((_, mutations)) => Emit::mutations(mutations),
        None => Emit::default(),
    }
}

/// 📡️ The gesture fact a host event is (law table `hostEvents` of the tool-machine gesture-drive corpus).
#[doc(hidden)]
pub fn gesture_host_event(event: &HostEvent) -> GestureHostEvent {
    match event {
        HostEvent::WindowBlurred { .. } => GestureHostEvent::Blur,
        HostEvent::PointerCaptureLost { .. } => GestureHostEvent::CaptureLost,
        HostEvent::UtilityChanged { .. } => GestureHostEvent::UtilityChanged,
        HostEvent::ToolChanged { .. } => GestureHostEvent::ToolChanged,
        HostEvent::Retiring { .. } => GestureHostEvent::Retiring,
        HostEvent::TimeTravelFrozen { .. } => GestureHostEvent::TimeTravelFrozen,
        HostEvent::BaseMoved { .. } => GestureHostEvent::BaseMoved,
    }
}
//#endregion 🔖️Tag

//#region 🔖️Runtime
/// 🎚️ One leaf of a press — every lane of its emit (design §13.1, §12, §20.1): an absolute document leaf, an owned child's
/// share, an app-config or a window-config mutation. Every lane rides the window's ONE scrub, so ONE ledger step decides
/// them all: a tick holds them as the press's provisional overlay, the release commits them as ONE transaction, a late input
/// of a closed press and a refused input leave every lane as it was, a host abort drops them all with zero trace.
#[doc(hidden)]
#[derive(Clone, semio_framework_value::RetireOwned)]
pub enum PressLeaf<M, CM> {
    Member(M),
    Child(ChildEmit),
    Config(CM),
    WindowConfig(WindowConfigMutation),
}

impl<M, CM> PressLeaf<M, CM> {
    pub fn member(&self) -> Option<&M> {
        match self {
            Self::Member(leaf) => Some(leaf),
            _ => None,
        }
    }

    pub fn config(&self) -> Option<&CM> {
        match self {
            Self::Config(leaf) => Some(leaf),
            _ => None,
        }
    }

    pub fn child(&self) -> Option<&ChildEmit> {
        match self {
            Self::Child(share) => Some(share),
            _ => None,
        }
    }

    pub fn window_config(&self) -> Option<&WindowConfigMutation> {
        match self {
            Self::WindowConfig(leaf) => Some(leaf),
            _ => None,
        }
    }
}

/// 🏛️ One resident construction admission per original owner family keeps a partly funded construction alive across turns.
#[derive(Default)]
pub struct ToolAdmissions{pub tag:semio_framework_job::OriginalConstructionAdmission,pub tag_retirement:semio_framework_job::OriginalConstructionAdmission,pub tagged:semio_framework_job::OriginalConstructionAdmission,pub settlement:semio_framework_job::OriginalConstructionAdmission,pub scrub:semio_framework_job::OriginalConstructionAdmission}

macro_rules! tool_admission_fields {
    ($($name:ident),+ $(,)?) => {
        const INITIAL_FIELDS: usize = [$(stringify!($name)),+].len();
        const INITIAL_COPY_BYTES: usize = 2 * std::mem::size_of::<semio_framework_job::OriginalConstructionAdmission>();

        unsafe fn initialize_field_at(target: *mut Self, index: usize, byte: usize, count: usize) -> Result<bool, semio_framework_value::ValueError> {
            let _: fn(&Self) = |Self { $($name: _,)+ }| {};
            if byte != 0 || count != Self::INITIAL_COPY_BYTES {
                return Err(semio_framework_value::ValueError::invariant("tool admission field requires its full copy extent"));
            }
            let slots = [$(unsafe { std::ptr::addr_of_mut!((*target).$name) }),+];
            let slot = slots.get(index).ok_or_else(|| semio_framework_value::ValueError::invariant("tool admission field cursor exceeds its inventory"))?;
            unsafe { slot.write(Default::default()) };
            Ok(true)
        }
    }
}

impl ToolAdmissions {
    tool_admission_fields!(tag, tag_retirement, tagged, settlement, scrub);
}
/// 🗂️ The instance's continuous-tool runtime: the per-window press ledger (every lane of a press as [`PressLeaf`]s),
/// [`GestureLedger`] (each window's ONE gesture slot, the slots admitted dispatches hold until they publish, and whether a
/// host fact ended a gesture since the last repaint) and [`TypingLedger`], the committed ⊕ provisional overlays every render seam reads while a press or run is open — the
/// document, the app config and each window's config —, the tag of the dispatch being admitted, the tags of admitted
/// operations until their completion publishes, and the logical tick that makes every typing clock unique.
pub struct ToolMachineRuntime<P, M:RetireOwned+Send+'static, C = NoConfig, CM = NoConfigMutation> {
    pub presses: ScrubLedger<PressLeaf<M, CM>>,
    pub gestures: GestureLedger<M>,
    pub gesture_operations: [Option<GestureOperation<M>>;ARTIFACT_LIVE_OUTPUT_SLOTS],
    pub gesture_retirement:Option<ControlledRetirement<GestureOperation<M>>>,
    pub gesture_ended: bool,
    pub gesture_admission_epoch: u64,
    pub typing: TypingLedger<M>,
    pub overlay: Option<Arc<P>>,
    overlay_generation: u64,
    pub provisional_generation: u64,
    pub config_overlay: Option<Arc<C>>,
    config_overlay_generation: u64,
    pub pending_overlay_aliases: Option<Vec<Arc<P>>>,
    pub overlay_alias_retirement: Option<ToolOriginalAliasBatch<P>>,
    pub pending_config_aliases: Option<Vec<Arc<C>>>,
    pub config_alias_retirement: Option<ToolOriginalAliasBatch<C>>,
    pub refold_owed: bool,
    pub refold_request:u64,
    pub window_overlays: BTreeMap<String, WindowConfigSnapshot>,
    pub ingress: Option<ToolTag>,
    pub operations: Vec<(u64, ToolTag)>,
    pub tick: u64,
    pub admissions: ToolAdmissions,
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub now_ms: Option<u64>,
}

impl<P,M:RetireOwned+Send+'static,C,CM> Default for ToolMachineRuntime<P,M,C,CM>{fn default()->Self{Self{presses:ScrubLedger::default(),gestures:GestureLedger::default(),gesture_operations:std::array::from_fn(|_|None),gesture_retirement:None,gesture_ended:false,gesture_admission_epoch:0,typing:TypingLedger::default(),overlay:None,overlay_generation:0,provisional_generation:0,config_overlay:None,config_overlay_generation:0,pending_overlay_aliases:None,overlay_alias_retirement:None,pending_config_aliases:None,config_alias_retirement:None,refold_owed:false,refold_request:0,window_overlays:BTreeMap::new(),ingress:None,operations:Vec::new(),tick:0,admissions:ToolAdmissions::default(),#[cfg(any(test,feature="artifact-app-testing"))]now_ms:None}}}


impl<P:'static,M:RetireOwned+Send+'static,C:'static,CM:'static> ToolMachineRuntime<P,M,C,CM>{
    /// 📋️ The final-address inventory includes enabled test-clock metadata.
    const ADMISSION_FIELD_START: usize = 22;
    const CLOCK_FIELD: usize = Self::ADMISSION_FIELD_START + ToolAdmissions::INITIAL_FIELDS;
    pub const INITIAL_FIELDS:usize=Self::CLOCK_FIELD+(if cfg!(any(test,feature="artifact-app-testing")){1}else{0});
    /// 📏️ Quotes one full live field or a bounded piece of a static absent field or array.
    pub fn initial_field_demands(field_index:usize,byte:usize,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{fn field<S,T>(_:fn(&S)->&T)->usize{std::mem::size_of::<T>()}Ok(match field_index{
  0=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.presses),depth:1,..Default::default()},
  1=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.gestures),depth:1,..Default::default()},
  2=>{let extent=field::<Self,_>(|owner|&owner.gesture_operations);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  3=>{let extent=field::<Self,_>(|owner|&owner.gesture_retirement);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  4=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.gesture_ended),depth:1,..Default::default()},
  5=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.typing),depth:1,..Default::default()},
  6=>{let extent=field::<Self,_>(|owner|&owner.overlay);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  7=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.overlay_generation),depth:1,..Default::default()},
  8=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.provisional_generation),depth:1,..Default::default()},
  9=>{let extent=field::<Self,_>(|owner|&owner.config_overlay);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  10=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.config_overlay_generation),depth:1,..Default::default()},
  11=>{let extent=field::<Self,_>(|owner|&owner.pending_overlay_aliases);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  12=>{let extent=field::<Self,_>(|owner|&owner.overlay_alias_retirement);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  13=>{let extent=field::<Self,_>(|owner|&owner.pending_config_aliases);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  14=>{let extent=field::<Self,_>(|owner|&owner.config_alias_retirement);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  15=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.refold_owed),depth:1,..Default::default()},
  16=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.refold_request),depth:1,..Default::default()},
  17=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.window_overlays),depth:1,..Default::default()},
  18=>{let extent=field::<Self,_>(|owner|&owner.ingress);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  19=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.operations),depth:1,..Default::default()},
  20=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.tick),depth:1,..Default::default()},
  21=>semio_framework_value::RetirementDemand{copy_bytes:2*field::<Self,_>(|owner|&owner.gesture_admission_epoch),depth:1,..Default::default()},
  field if (Self::ADMISSION_FIELD_START..Self::CLOCK_FIELD).contains(&field) => semio_framework_value::RetirementDemand { copy_bytes: ToolAdmissions::INITIAL_COPY_BYTES, depth: 1, ..Default::default() },
  #[cfg(any(test,feature="artifact-app-testing"))]
  index if index == Self::CLOCK_FIELD =>{let extent=field::<Self,_>(|owner|&owner.now_ms);if byte>extent{return Err(semio_framework_value::ValueError::invariant("tool machine absent cursor exceeds its extent"))}semio_framework_value::RetirementDemand{copy_bytes:if byte==extent{0}else{body.max(1).min(extent-byte)},depth:1,..Default::default()}},
  _=>return Err(semio_framework_value::ValueError::invariant("tool machine initial cursor exceeds its inventory")),
 })}
    /// 🖋️ Initializes one admitted field extent at its final address without a large temporary.
    /// # Safety
    /// The target is exclusive caller-funded storage and its retained field/byte cursor advances only after success.
    pub unsafe fn initialize_field_at(target:*mut Self,field_index:usize,byte:usize,count:usize)->Result<bool,semio_framework_value::ValueError>{fn field<S,T>(_:fn(&S)->&T)->usize{std::mem::size_of::<T>()}match field_index{
  0=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.presses){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).presses).write(ScrubLedger::default());}Ok(true)},
  1=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.gestures){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).gestures).write(GestureLedger::default());}Ok(true)},
  2=>unsafe{semio_framework_value::initialization::initialize_absent_array_at(std::ptr::addr_of_mut!((*target).gesture_operations),byte,count)},
  3=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).gesture_retirement),byte,count)},
  4=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.gesture_ended){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).gesture_ended).write(false);}Ok(true)},
  5=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.typing){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).typing).write(TypingLedger::default());}Ok(true)},
  6=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).overlay),byte,count)},
  7=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.overlay_generation){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).overlay_generation).write(0);}Ok(true)},
  8=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.provisional_generation){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).provisional_generation).write(0);}Ok(true)},
  9=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).config_overlay),byte,count)},
  10=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.config_overlay_generation){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).config_overlay_generation).write(0);}Ok(true)},
  11=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).pending_overlay_aliases),byte,count)},
  12=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).overlay_alias_retirement),byte,count)},
  13=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).pending_config_aliases),byte,count)},
  14=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).config_alias_retirement),byte,count)},
  15=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.refold_owed){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).refold_owed).write(false);}Ok(true)},
  16=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.refold_request){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).refold_request).write(0);}Ok(true)},
  17=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.window_overlays){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).window_overlays).write(BTreeMap::new());}Ok(true)},
  18=>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).ingress),byte,count)},
  19=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.operations){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).operations).write(Vec::new());}Ok(true)},
  20=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.tick){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).tick).write(0);}Ok(true)},
  21=>{if byte!=0||count!=2*field::<Self,_>(|owner|&owner.gesture_admission_epoch){return Err(semio_framework_value::ValueError::invariant("tool machine live field requires its full copy extent"))}unsafe{std::ptr::addr_of_mut!((*target).gesture_admission_epoch).write(0);}Ok(true)},
  field if (Self::ADMISSION_FIELD_START..Self::CLOCK_FIELD).contains(&field) => unsafe { ToolAdmissions::initialize_field_at(std::ptr::addr_of_mut!((*target).admissions), field - Self::ADMISSION_FIELD_START, byte, count) },
  #[cfg(any(test,feature="artifact-app-testing"))]
  field if field == Self::CLOCK_FIELD =>unsafe{semio_framework_value::initialization::initialize_absent_field_at(std::ptr::addr_of_mut!((*target).now_ms),byte,count)},
  _=>Err(semio_framework_value::ValueError::invariant("tool machine initial cursor exceeds its inventory")),
 }}

}

impl<P, M: RetireOwned + protocol::StoreMutationFor<P>, C, CM: Mutation<C> + ColdMutation<C> + Clone + 'static> ToolMachineRuntime<P, M, C, CM> {
    /// 🔎️ The open typing runs.
    pub fn typing(&self) -> &TypingLedger<M> {
        &self.typing
    }

    /// 🖐️ Every window's open gesture.
    pub fn gestures(&self) -> &GestureLedger<M> {
        &self.gestures
    }

    /// 🪞️ The document every render seam reads: `committed` with every open press's, gesture's and run's provisional leaves, else
    /// `committed`. A command, a poll and a context menu keep deciding over what landed.
    pub fn overlay_or<'a>(&'a self, committed: &'a Arc<P>) -> &'a Arc<P> {
        self.overlay.as_ref().unwrap_or(committed)
    }

    /// 🧾️ Every open press's and run's provisional leaves in the overlay's fold order, in value form — what a derived view
    /// (a preview evaluated by a retained job) folds onto the committed document it reads; empty while nothing is open. The
    /// shares of owned children follow as [`ProvisionalChildLeaf`] values.
    pub fn provisional_values(&self) -> Vec<DslValue> {
        let typing = self.typing.windows().filter_map(|window| self.typing.open(window)).flat_map(|state| state.net.iter());
        let children = self.presses.provisional().filter_map(PressLeaf::child).map(|share| semio_framework_value::ToValue::to_value(&ProvisionalChildLeaf { child_slot: share.slot.clone(), child_id: share.child_id.clone(), child_ops: share.ops.clone() }));
        self.presses.provisional().filter_map(PressLeaf::member).chain(self.gestures.provisional()).chain(typing).map(semio_framework_value::ToValue::to_value).chain(children).collect()
    }

    /// ⏰️ The clock of one typing input: the wall clock with a logical tick unique to this instance, so two runs opened in
    /// the same millisecond never mint the same transaction id.
    pub fn clock(&mut self) -> HybridLogicalTimestamp {
        self.tick = self.tick.wrapping_add(1);
        #[cfg(any(test, feature = "artifact-app-testing"))]
        if let Some(physical_ms) = self.now_ms {
            return HybridLogicalTimestamp { actor: 0, physical_ms, logical: self.tick };
        }
        semio_framework_tool_machine::authoring_clock(self.tick)
    }

    /// 🏪️ Refolds the overlay on `committed` (store generation `generation`) when a press or run changed or the document
    /// moved under one. Scrub leaves are absolute and fold on any base (a leaf the base refuses is skipped); a typing run
    /// whose leaves the moved base refuses is a conflict and aborts with zero trace (`baseMoved`). Answers every snapshot
    /// alias the refold displaced (the caller retires them through the store, never plainly) and every aborted run.
    pub fn follow(&mut self, committed: &Arc<P>, generation: u64, changed: bool) -> (Vec<Arc<P>>, Vec<ToolStep<M>>) where P: Clone,M: protocol::StoreMutationFor<P> {
        if self.presses.provisional().all(|leaf| leaf.member().is_none()) && self.gestures.is_empty() && self.typing.is_empty() {
            let dropped: Vec<Arc<P>> = self.overlay.take().into_iter().collect();
            self.provisional_generation = self.provisional_generation.wrapping_add(u64::from(!dropped.is_empty()));
            return (dropped, Vec::new());
        }
        if !changed && self.overlay.is_some() && self.overlay_generation == generation {
            return (Vec::new(), Vec::new());
        }
        let mut displaced = Vec::new();
        let mut running: Option<Arc<P>> = None;
        for leaf in self.presses.provisional().filter_map(PressLeaf::member).chain(self.gestures.provisional()) {
            fold_leaf(committed, &mut running, &mut displaced, leaf);
        }
        let mut conflicts = Vec::new();
        for window in self.typing.windows() {
            let state = self.typing.open(window).expect("a listed run is open");
            let checkpoint = running.clone();
            if !state.net.iter().all(|leaf| fold_leaf(committed, &mut running, &mut displaced, leaf)) {
                displaced.extend(std::mem::replace(&mut running, checkpoint));
                conflicts.push(window.to_string());
            }
        }
        let aborted = conflicts.iter().map(|window| self.typing.abort(window, ToolAbortReason::BaseMoved)).collect();
        displaced.extend(self.overlay.replace(running.unwrap_or_else(|| Arc::clone(committed))));
        self.overlay_generation = generation;
        self.provisional_generation = self.provisional_generation.wrapping_add(1);
        (displaced, aborted)
    }

    /// 📱️ The app config every render seam reads: committed with every held press's config mutations, else `committed`.
    pub fn config_overlay_or<'a>(&'a self, committed: &'a Arc<C>) -> &'a Arc<C> {
        self.config_overlay.as_ref().unwrap_or(committed)
    }

    /// ⚙️ Refolds the app-config overlay on `committed` (config generation `generation`) when a held press changed or the
    /// config moved under one; answers the displaced aliases (retired by the caller through the config store).
    pub fn follow_config(&mut self, committed: &Arc<C>, generation: u64, changed: bool) -> Vec<Arc<C>> where C: Clone,CM:protocol::ColdMutation<C> {
        if self.presses.provisional().all(|leaf| leaf.config().is_none()) {
            return self.config_overlay.take().into_iter().collect();
        }
        if !changed && self.config_overlay.is_some() && self.config_overlay_generation == generation {
            return Vec::new();
        }
        let (mut running, mut displaced) = (None, Vec::new());
        for leaf in self.presses.provisional().filter_map(PressLeaf::config) {
            fold_leaf(committed, &mut running, &mut displaced, leaf);
        }
        displaced.extend(self.config_overlay.replace(running.unwrap_or_else(|| Arc::clone(committed))));
        self.config_overlay_generation = generation;
        self.provisional_generation = self.provisional_generation.wrapping_add(1);
        displaced
    }
}
//#endregion 🔖️Runtime

//#region 🧪️Tests

//#endregion 🧪️Tests

/// 🔁️ Continuous overlays use the same original semantic producer as retained run operations.

#[path="🔁️follow/🦀️.rs"]
mod original_follow;
pub use original_follow::{OriginalToolMachineFollow,OriginalToolMachineFollowSlot};

#[path="🧵️settlement/🦀️.rs"]
mod original_press_settlement;
pub use original_press_settlement::{OriginalPressSettlement,PressWait,unit_settled_items};

#[path="🏷️tag/🧵️original/🦀️.rs"]
mod original_tool_tag;
pub use original_tool_tag::{original_tool_tag_selection,OriginalToolTagCapture,OriginalToolTagSource,OriginalToolTagKind,OriginalToolWindow};

impl<P,M:RetireOwned+Send+Sync+'static,C,CM:Send+Sync+'static> ToolMachineRuntime<P,M,C,CM>{
    /// ✊️ The document leaves of every open press, gesture and run in the overlay's fold order: what the user holds and
    /// has not committed.
    pub fn provisional_mutations(&self) -> impl Iterator<Item = &M> {
        let gestures = self.gestures.windows().filter_map(|window| self.gestures.open(window)).flat_map(|gesture| gesture.entries.iter().map(|(_, mutation)| mutation));
        let typing = self.typing.windows().filter_map(|window| self.typing.open(window)).flat_map(|state| state.net.iter());
        self.presses.provisional().filter_map(PressLeaf::member).chain(gestures).chain(typing)
    }

    /// 🧮️ The source revisions of the presses, gestures and typing runs: they move with every change of what the user
    /// holds, before the overlay is refolded.
    pub fn provisional_revisions(&self) -> [u64; 3] {
        [self.presses.original_revision(), self.gestures.original_revision(), self.typing.original_revision()]
    }
}

impl<P,M:RetireOwned+Send+'static,C,CM> ToolMachineRuntime<P,M,C,CM>{
    /// 🖐️ Checks the gesture lane excluding the publishing command's own operation.
    pub fn child_publication_gesture_clear(&self, own_operation: Option<u64>) -> bool {
        self.gestures.is_empty() && self.gesture_operations.iter().flatten()
            .all(|entry| Some(entry.operation) == own_operation || entry.settled)
    }

    /// 🔏️ Proves that only the publishing command acquired a gesture slot after capture.
    pub fn child_publication_gesture_current(&self, epoch: u64, operation: u64) -> bool {
        epoch.checked_add(1) == Some(self.gesture_admission_epoch)
            && self.child_publication_gesture_clear(Some(operation))
    }

    /// 🔢️ Bumped whenever the overlay is refolded or dropped (a tick, a release, a host abort, a moved base), so a derived
    /// view knows its provisional input changed even when no edit landed.
    pub fn provisional_generation(&self) -> u64 {
        self.provisional_generation
    }

    pub fn operation_tag(&self,operation:u64)->Option<&ToolTag>{self.operations.iter().find(|(owner,_)|*owner==operation).map(|(_,tag)|tag)}

    pub fn take_operation(&mut self, operation: u64) -> Option<ToolTag> {
        let index = self.operations.iter().position(|(owner, _)| *owner == operation)?;
        Some(self.operations.remove(index).1)
    }

}
