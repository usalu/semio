//! 🫧️ Scrub tool: the scrub statechart, its host and the scrub ledger that folds a scrubbed value into one transaction.

use super::*;

//#region 🔖️Scrub
/// 🎛️ The argument naming the press a continuous control's dispatch belongs to (`"<control>:<ms>"`); a dispatch
/// without it is a plain one-shot edit.
pub const SCRUB_GESTURE_ARG: &str = "gesture";
/// 🏁️ The argument marking the release (`true`) of a press.
pub const SCRUB_COMMIT_ARG: &str = "commit";
/// 🧯️ The argument carrying a host cancel's [`ToolAbortReason`] (`blur`, `captureLost`, `frozen`, `baseMoved`,
/// `retired`); the dispatch carries no value.
pub const SCRUB_ABORT_ARG: &str = "abort";

/// 🎚️ Where one dispatch of a continuous control (slider, held spinner, number field) sits in its press.
#[derive(Clone, Debug, PartialEq, Eq,semio_framework_value::RetireOwned)]
pub enum ScrubPhase {
    Tick { gesture: String },
    Commit { gesture: String },
    Abort { gesture: String, reason: ToolAbortReason },
}

impl ScrubPhase {
    /// 🧩️ Reads the scrub arguments: `None` without a non-empty `gesture` (a one-shot dispatch) or with an unknown
    /// abort reason; `abort` wins over `commit`.
    pub fn parse(gesture: Option<&str>, commit: Option<bool>, abort: Option<&str>) -> Option<Self> {
        let gesture = gesture.filter(|gesture| !gesture.is_empty())?.to_string();
        match abort {
            Some(reason) => ToolAbortReason::parse(reason).map(|reason| Self::Abort { gesture, reason }),
            None if commit == Some(true) => Some(Self::Commit { gesture }),
            None => Some(Self::Tick { gesture }),
        }
    }

    /// 🆔️ The press this dispatch belongs to.
    pub fn gesture(&self) -> &str {
        match self {
            Self::Tick { gesture } | Self::Commit { gesture } | Self::Abort { gesture, .. } => gesture,
        }
    }

    /// 🧮️ The scrub input of this phase once the plugin's leaf constructor produced the ABSOLUTE `leaves` of its value
    /// (`set-x{target, value}`); an abort carries none.
    pub fn input<M>(self, leaves: Vec<M>) -> ScrubInput<M> {
        match self {
            Self::Tick { gesture } => ScrubInput::Tick { gesture, leaves },
            Self::Commit { gesture } => ScrubInput::Commit { gesture, leaves },
            Self::Abort { reason, .. } => ScrubInput::Abort { reason },
        }
    }
}

/// 📥️ What reaches a scrub: a live value's absolute leaves, the release's leaves, or a host cancel.
#[derive(Clone, Debug, PartialEq,semio_framework_value::RetireOwned)]
pub enum ScrubInput<M> {
    Tick { gesture: String, leaves: Vec<M> },
    Commit { gesture: String, leaves: Vec<M> },
    Abort { reason: ToolAbortReason },
}

/// 🧰️ A scrub's tool state: the press it follows and how many keyed leaves (`"0"`, `"1"`, …) its transaction holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScrubContext {
    pub gesture: Option<String>,
    pub keys: usize,
}

/// 📣️ The scrub statechart's events; the host cancel is the runner's [`ToolMachineRunner::abort`], never an event.
#[derive(Clone, Debug, PartialEq)]
pub enum ScrubEvent<M> {
    Tick { gesture: String, leaves: Vec<M> },
    Commit { gesture: String, leaves: Vec<M> },
}

impl<M: Clone> machine::StatechartEvent for ScrubEvent<M> {
    const EVENT_COUNT: u16 = 2;

    fn event_id(&self) -> machine::EventId {
        match self {
            Self::Tick { .. } => machine::EventId(0),
            Self::Commit { .. } => machine::EventId(1),
        }
    }

    fn event_name(id: machine::EventId) -> &'static str {
        match id.0 {
            0 => "Tick",
            1 => "Commit",
            _ => "?",
        }
    }
}

/// 🖥️ The ONE continuous-control tool: `idle → scrubbing` on a `Tick` (the press opens), `scrubbing → scrubbing` on a
/// `Tick` of the same press, `Commit` of the same press back to `idle` (a `Commit` from `idle` is a one-shot press).
/// Every tick replaces the transaction's entries with the tick's absolute leaves (upsert by position, retract the
/// rest), so the transaction always holds the net value; the release commits ONE edit, a host abort leaves zero
/// trace. The plugin supplies only its leaf constructor. Tables are M-independent and pinned against the
/// `statechart!` compilation of the same chart by the unit laws.
pub struct ScrubMachine<M>(std::marker::PhantomData<fn() -> M>);

const SCRUB_NODES: [machine::NodeDef; 3] = [
    machine::NodeDef { stable_id: "root", kind: machine::NodeKind::Compound, parent: None, initial: Some(machine::NodeId(1)), children: &[machine::NodeId(1), machine::NodeId(2)], entry_actions: &[], exit_actions: &[], invokes: &[], timers: &[], doc_index: 0 },
    machine::NodeDef { stable_id: "idle", kind: machine::NodeKind::Atomic, parent: Some(machine::NodeId(0)), initial: None, children: &[], entry_actions: &[], exit_actions: &[], invokes: &[], timers: &[], doc_index: 1 },
    machine::NodeDef { stable_id: "scrubbing", kind: machine::NodeKind::Atomic, parent: Some(machine::NodeId(0)), initial: None, children: &[], entry_actions: &[], exit_actions: &[], invokes: &[], timers: &[], doc_index: 2 },
];

const SCRUB_TRANSITIONS: [machine::TransitionDef; 4] = [
    machine::TransitionDef { source: machine::NodeId(1), trigger: machine::Trigger::Event(machine::EventId(0)), guard: None, targets: &[machine::NodeId(2)], kind: machine::TransitionKind::External, actions: &[machine::ActionId(0)], doc_index: 0 },
    machine::TransitionDef { source: machine::NodeId(1), trigger: machine::Trigger::Event(machine::EventId(1)), guard: None, targets: &[machine::NodeId(1)], kind: machine::TransitionKind::External, actions: &[machine::ActionId(1)], doc_index: 1 },
    machine::TransitionDef { source: machine::NodeId(2), trigger: machine::Trigger::Event(machine::EventId(0)), guard: Some(machine::GuardId(0)), targets: &[machine::NodeId(2)], kind: machine::TransitionKind::External, actions: &[machine::ActionId(0)], doc_index: 2 },
    machine::TransitionDef { source: machine::NodeId(2), trigger: machine::Trigger::Event(machine::EventId(1)), guard: Some(machine::GuardId(0)), targets: &[machine::NodeId(1)], kind: machine::TransitionKind::External, actions: &[machine::ActionId(1)], doc_index: 3 },
];

/// 🔏️ The `statechart!` fingerprint of the scrub chart (restore gate of a persisted scrub).
pub const SCRUB_FINGERPRINT: u64 = 16240238296638685209;
/// 🗺️ The `statechart!` manifest of the scrub chart.
pub const SCRUB_MANIFEST_JSON: &str = r#"{"id":"scrub","states":[{"id":"root","parent":null},{"id":"idle","parent":0},{"id":"scrubbing","parent":0}],"events":["Tick","Commit"],"transitionCount":4}"#;

impl<M: Clone + 'static> ScrubMachine<M> {
    pub(crate) const DEFINITION: MachineDefinition<Self> = MachineDefinition {
        id: "scrub",
        nodes: &SCRUB_NODES,
        transitions: &SCRUB_TRANSITIONS,
        context_from_input: scrub_context,
        make_output: None,
        guards: &[scrub_same_gesture::<M>],
        actions: &[scrub_follow::<M>, scrub_settle::<M>],
        fingerprint: SCRUB_FINGERPRINT,
        manifest_json: SCRUB_MANIFEST_JSON,
    };
}

impl<M: Clone + 'static> Machine for ScrubMachine<M> {
    type Context = ScrubContext;
    type Event = ScrubEvent<M>;
    type Input = ScrubContext;
    type Output = ();
    type Effect = ToolYield<M>;
    type Config = machine::BitSet<1>;

    fn definition() -> &'static MachineDefinition<Self> {
        &Self::DEFINITION
    }
}

fn scrub_context(input: ScrubContext) -> ScrubContext {
    input
}

fn scrub_same_gesture<M>(context: &ScrubContext, event: Option<&ScrubEvent<M>>) -> bool {
    matches!(event, Some(ScrubEvent::Tick { gesture, .. } | ScrubEvent::Commit { gesture, .. }) if context.gesture.as_deref() == Some(gesture.as_str()))
}

fn scrub_follow<M: Clone + 'static>(context: &mut ScrubContext, event: Option<&ScrubEvent<M>>, sink: &mut Vec<Command<ScrubMachine<M>>>) {
    let Some(ScrubEvent::Tick { gesture, leaves }) = event else { return };
    context.gesture = Some(gesture.clone());
    scrub_replace(context, leaves, sink);
}

fn scrub_settle<M: Clone + 'static>(context: &mut ScrubContext, event: Option<&ScrubEvent<M>>, sink: &mut Vec<Command<ScrubMachine<M>>>) {
    let Some(ScrubEvent::Commit { leaves, .. }) = event else { return };
    scrub_replace(context, leaves, sink);
    sink.push(Command::Effect(ToolYield::Commit));
    *context = ScrubContext::default();
}

fn scrub_replace<M: Clone + 'static>(context: &mut ScrubContext, leaves: &[M], sink: &mut Vec<Command<ScrubMachine<M>>>) {
    sink.extend(leaves.iter().enumerate().map(|(index, leaf)| Command::Effect(ToolYield::upsert(index.to_string(), leaf.clone()))));
    sink.extend((leaves.len()..context.keys).map(|index| Command::Effect(ToolYield::retract(index.to_string()))));
    context.keys = leaves.len();
}

/// 🧷️ The scrub's host: the chart declares no timer, no invoke and no foreign effect, so every duty is empty.
pub struct ScrubHost;

impl<M: Clone + 'static> Host<ScrubMachine<M>> for ScrubHost {
    fn execute_effect(&mut self, _actor: machine::ActorId, _effect: ToolYield<M>) {}
    fn schedule(&mut self, _actor: machine::ActorId, _timer: TimerId, _delay_ms: u64) {}
    fn cancel_timer(&mut self, _actor: machine::ActorId, _timer: TimerId) {}
    fn start_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn cancel_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn now_ms(&self) -> u64 {
        0
    }
}

/// 📂️ One window's open scrub between dispatches (window transient, ephemeral local-only, never history): the
/// configuration by stable ids, the authoring tool `<appId>#<verb>` and actor, the press, the document revision it
/// opened on, and the open transaction with its keyed leaves.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct ScrubState<M> {
    pub states: Vec<String>,
    pub tool: String,
    pub actor: ActorId,
    pub gesture: String,
    pub base_revision: String,
    pub transaction: TransactionRef,
    pub entries: Vec<(String, M)>,
}

/// 🌀️ One press of a continuous control: [`ScrubMachine`] under a [`ToolMachineRunner`], opened on one document
/// revision. A tick or release of ANOTHER press first host-aborts the open one (`captureLost`).
pub struct Scrub<M: Clone + 'static> {
    pub(crate) runner: ToolMachineRunner<ScrubMachine<M>, ScrubHost>,
    pub(crate) base_revision: String,
}

impl<M: Clone + 'static> Scrub<M> {
    /// 🚀️ A scrub at rest for `tool` (`<appId>#<verb>`) by `actor` on the document revision `base_revision`.
    pub fn start(tool: impl Into<String>, actor: ActorId, base_revision: impl Into<String>) -> Self {
        let runner = ToolMachineRunner::start(tool, actor, ScrubContext::default(), ScrubHost).expect("the scrub chart yields nothing while entering");
        Self { runner, base_revision: base_revision.into() }
    }

    /// ⏯️ The scrub a window persisted, restored by stable ids with its open transaction; a state the chart cannot
    /// restore is refused (`Closed`), so the caller drops it with zero trace.
    pub fn resume(state: ScrubState<M>) -> Result<Self, ToolRefusal> {
        let persisted = machine::PersistedSnapshot { version: 1, fingerprint: SCRUB_FINGERPRINT, states: state.states, history: Vec::new(), done: false };
        let context = ScrubContext { gesture: Some(state.gesture), keys: state.entries.len() };
        let snapshot = machine::restore::<ScrubMachine<M>, machine::NoMigrations>(&persisted, context, &[]).map_err(|_| ToolRefusal::Closed)?;
        let transaction = ToolTransaction::resume(state.transaction, state.entries);
        let runner = ToolMachineRunner::resume(state.tool, state.actor, ScrubContext::default(), snapshot, Some(transaction), ScrubHost)?;
        Ok(Self { runner, base_revision: state.base_revision })
    }

    /// 🔓️ The press the scrub follows, while one is open.
    pub fn gesture(&self) -> Option<&str> {
        self.runner.snapshot().context.gesture.as_deref()
    }

    /// 📐️ The document revision the scrub opened on.
    pub fn base_revision(&self) -> &str {
        &self.base_revision
    }

    /// 🔧️ The authoring tool id.
    pub fn tool(&self) -> &str {
        self.runner.tool()
    }

    /// 📝️ The open transaction: the provisional leaves the preview overlays.
    pub fn transaction(&self) -> Option<&ToolTransaction<M>> {
        self.runner.transaction()
    }

    /// 📨️ Runs one input on `clock`: a host abort drops the open transaction with zero trace; a tick or release of
    /// another press first host-aborts the open one (`captureLost`).
    pub fn send(&mut self, input: ScrubInput<M>, clock: HybridLogicalTimestamp) -> Result<ToolStep<M>, ToolRefusal> where M:Clone {
        let event = match input {
            ScrubInput::Abort { reason } => return Ok(self.runner.abort(reason)),
            ScrubInput::Tick { gesture, leaves } => ScrubEvent::Tick { gesture, leaves },
            ScrubInput::Commit { gesture, leaves } => ScrubEvent::Commit { gesture, leaves },
        };
        let (ScrubEvent::Tick { gesture, .. } | ScrubEvent::Commit { gesture, .. }) = &event;
        if self.gesture().is_some_and(|open| open != gesture) {
            self.runner.abort(ToolAbortReason::CaptureLost);
        }
        self.runner.send(event, clock)
    }

    /// 💾️ The state to persist: `Some` only while a transaction is open.
    pub fn persist(self) -> Option<ScrubState<M>> {
        let (tool, actor) = (self.runner.tool().to_string(), self.runner.actor().clone());
        let (snapshot, transaction) = self.runner.into_parts();
        let transaction = transaction.filter(|transaction| transaction.state() == ToolTransactionState::Open)?;
        let gesture = snapshot.context.gesture.clone()?;
        Some(ScrubState { states: machine::persist(&snapshot).states, tool, actor, gesture, base_revision: self.base_revision, transaction: transaction.reference().clone(), entries: transaction.entries().to_vec() })
    }
}

/// 🗂️ Every window's open scrub (at most one per window) plus the press each window last closed, so a late tick of
/// a settled or cancelled press leaves zero trace. Pure: the runtime keeps one per app instance and overlays
/// [`Self::provisional`] on the committed document for every render. A host abort that meets a row lent to a retained read
/// or to the original writer is deferred on the row (law `🔗️read/🧪️tests/⏸️deferred`): the scrub is ended at once for
/// every reader of the ledger, and [`ScrubLedger::settle_deferred_aborts`] drops it once the row is released.
#[derive(Debug,PartialEq)]
pub(super) struct ScrubWindow<M>{key:semio_framework_value::SharedUtf8,state:RetainedOriginalSlot<ScrubState<M>>,closed:Option<String>,deferred:Option<ToolAbortReason>}
#[derive(Debug,PartialEq)]
pub struct ScrubLedger<M>{pub(super) source_revision:u64,pub(super) live_windows:usize,pub(super) windows:Vec<ScrubWindow<M>>,pub(super) writing:bool}
impl<M> Default for ScrubLedger<M>{fn default()->Self{Self{source_revision:0,live_windows:0,windows:Vec::new(),writing:false}}}
impl<M> ScrubLedger<M>{
 fn position(&self,window:&str)->Result<usize,usize>{self.windows.binary_search_by(|row|row.key.as_str().cmp(window))}
 pub(crate) fn slot(&self,window:&str)->Option<&RetainedOriginalSlot<ScrubState<M>>>{self.position(window).ok().map(|index|&self.windows[index].state)}
 pub(crate) fn slot_mut(&mut self,window:&str)->Option<&mut RetainedOriginalSlot<ScrubState<M>>>{let index=self.position(window).ok()?;Some(&mut self.windows[index].state)}
 fn cold_resident(&mut self,window:&str)->&mut ScrubWindow<M>{let index=match self.position(window){Ok(index)=>index,Err(index)=>{self.windows.insert(index,ScrubWindow{key:window.to_string().into(),state:RetainedOriginalSlot::vacant(),closed:None,deferred:None});index}};&mut self.windows[index]}
 fn cold_take(&mut self,window:&str)->Option<ScrubState<M>>{let row=self.slot_mut(window)?;if row.is_empty()||row.has_read(){return None}let original=std::mem::replace(row,RetainedOriginalSlot::vacant());Some(original.try_into_original().unwrap_or_else(|_|unreachable!("unissued original scrub row")))}
 fn cold_install(&mut self,window:&str,state:ScrubState<M>){self.cold_resident(window).state=RetainedOriginalSlot::new(state)}
 fn cold_close_gesture(&mut self,window:&str,gesture:String){self.cold_resident(window).closed=Some(gesture)}
 pub fn closed(&self,window:&str)->Option<&str>{self.position(window).ok().and_then(|index|self.windows[index].closed.as_deref())}
 pub fn closed_presses(&self)->impl Iterator<Item=(&str,&str)>{self.windows.iter().filter_map(|row|row.closed.as_deref().map(|gesture|(row.key.as_str(),gesture)))}
}

impl<M: 'static> ScrubLedger<M> {
    /// 🪪️ Identifies the original provisional source across a multi-turn complete-prefix refold.
    pub fn source_revision(&self)->u64{self.source_revision}
    fn resident(&self,window:&str)->bool{self.slot(window).is_some_and(|slot|!slot.is_empty())}
    fn update_live_windows(&mut self,window:&str,was_open:bool){let open=self.resident(window);if open&&!was_open{self.live_windows+=1;}else if was_open&&!open{self.live_windows-=1;}}
    fn change_source_revision(&mut self){self.source_revision=self.source_revision.checked_add(1).expect("original tool source revision exhausted");}

    /// 🛋️ Whether no window holds an open scrub.
    pub fn is_empty(&self) -> bool {
        self.live_windows==0
    }

    /// 🔎️ The open scrub of `window`; a scrub whose abort waits on its row is already ended.
    pub fn open(&self, window: &str) -> Option<&ScrubState<M>> {
        self.position(window).ok().map(|index|&self.windows[index]).filter(|row|!row.state.is_empty()&&row.deferred.is_none()).map(|row|row.state.get())
    }

    /// 🪟️ The windows holding an open scrub, in window id order.
    pub fn windows(&self) -> impl Iterator<Item = &str> {
        self.windows.iter().filter(|row|!row.state.is_empty()&&row.deferred.is_none()).map(|row|row.key.as_str())
    }

    /// 👁️ Every open scrub's provisional leaves, window by window in window id order — the overlay a render applies
    /// on the committed document; never history.
    pub fn provisional(&self) -> impl Iterator<Item = &M> {
        self.windows.iter().filter(|row|!row.state.is_empty()).flat_map(|row|row.state.get().entries.iter().map(|(_,leaf)|leaf))
    }

    /// 🧾️ Why a writer of `window`'s press cannot be admitted right now, named for the wait that reports it: another original writer holds the whole ledger, a retained read holds the window's slot (the tool follow's walk, or any other reader), or nothing does.
    pub fn writer_blocker(&self, window: &str) -> &'static str {
        if self.writing { "another original writer holds the press ledger" } else if self.slot(window).is_some_and(RetainedOriginalSlot::has_read) { "a retained read holds the press slot" } else { "neither a writer nor a read holds the press slot" }
    }

    /// 📮️ Runs one input of `window`'s press. A tick or release of the press the window last closed is a silent no-op;
    /// an open scrub of another tool or opened on another document revision is host-aborted first (`captureLost`,
    /// `baseMoved`, zero trace), so the input opens a fresh transaction on the current revision — the leaves are
    /// absolute. The release closes the press. A refused input leaves the ledger exactly as it was: the press stays open,
    /// so a retry or a host abort decides.
    pub fn send(&mut self, window: &str, tool: &str, actor: &ActorId, base_revision: &str, input: &mut Option<ScrubInput<M>>, clock: HybridLogicalTimestamp) -> Result<ToolStep<M>, ToolRefusal> where M:Clone {
        if self.writing||self.slot(window).is_some_and(RetainedOriginalSlot::has_read){return Err(ToolRefusal::Unclosed);}
        self.settle_deferred(window);
        let (gesture, release) = match input.as_ref().ok_or(ToolRefusal::Closed)? {
            ScrubInput::Abort { reason } => return Ok(self.abort(window, None, *reason)),
            ScrubInput::Tick { gesture, .. } => (gesture.clone(), false),
            ScrubInput::Commit { gesture, .. } => (gesture.clone(), true),
        };
        if self.closed(window)==Some(gesture.as_str()) {
            return Ok(ToolStep::Idle);
        }
        let was_open=self.resident(window);
        let previous = self.cold_take(window);
        let mut scrub = match previous.clone().filter(|state| state.tool == tool && state.base_revision == base_revision).map(Scrub::resume) {
            Some(Ok(scrub)) => scrub,
            _ => Scrub::start(tool, actor.clone(), base_revision),
        };
        let step = scrub.send(input.take().expect("original scrub input admitted after source fencing"), clock);
        if step.is_err() {
            if let Some(previous) = previous {
                self.cold_install(window,previous);
            }
            return step;
        }
        if release {
            self.cold_close_gesture(window,gesture);
        }
        if let Some(state) = scrub.persist() {
            self.cold_install(window,state);
        }
        self.update_live_windows(window,was_open);
        self.change_source_revision();
        step
    }

    /// 🛑️ Host cancel of `window`'s open scrub (only of the press `gesture` when named): zero trace, and the press is
    /// closed so its late ticks stay silent. `Aborted(ref, reason)`, or `Idle` when no such scrub was open. A row lent to a
    /// retained read or to the original writer keeps the fact (the first one wins) and [`Self::settle_deferred_aborts`]
    /// ends its scrub once the row is released; the original writer's row keeps its press as the writer leaves it.
    pub fn abort(&mut self, window: &str, gesture: Option<&str>, reason: ToolAbortReason) -> ToolStep<M> {
        if self.writing||self.slot(window).is_some_and(RetainedOriginalSlot::has_read){
            self.defer_abort(window,gesture,reason);
            return ToolStep::Idle;
        }
        if let Some(gesture) = gesture {
            self.cold_close_gesture(window,gesture.to_string());
        }
        let deferred=self.position(window).ok().and_then(|index|self.windows[index].deferred.take());
        match self.cold_take(window) {
            Some(state) if deferred.is_some()||gesture.is_none_or(|gesture| gesture == state.gesture) => {
                self.live_windows-=1;self.change_source_revision();
                self.cold_close_gesture(window,state.gesture);
                ToolStep::Aborted(state.transaction, deferred.unwrap_or(reason))
            }
            Some(state) => {
                self.cold_install(window,state);
                ToolStep::Idle
            }
            None => ToolStep::Idle,
        }
    }

    fn defer_abort(&mut self,window:&str,gesture:Option<&str>,reason:ToolAbortReason){
        let writing=self.writing;
        let Ok(index)=self.position(window) else { return };
        let row=&mut self.windows[index];
        if let Some(gesture)=gesture.filter(|_|!writing){row.closed=Some(gesture.to_string());}
        if row.deferred.is_some()||row.state.is_empty(){return}
        if gesture.is_none_or(|gesture|!writing&&gesture==row.state.get().gesture){row.deferred=Some(reason);}
    }

    fn settle_deferred(&mut self,window:&str)->Option<ToolStep<M>>{
        let index=self.position(window).ok()?;
        if self.writing||self.windows[index].state.has_read()||self.windows[index].deferred.is_none(){return None}
        Some(self.abort(window,None,ToolAbortReason::Tool))
    }

    /// ⏯️ Ends every scrub whose host abort waited on a row since released by its retained read and the original writer:
    /// one `Aborted` step per scrub with the deferred fact's reason, in window id order.
    pub fn settle_deferred_aborts(&mut self) -> Vec<ToolStep<M>> {
        if self.writing{return Vec::new()}
        let ready:Vec<semio_framework_value::SharedUtf8>=self.windows.iter().filter(|row|row.deferred.is_some()&&!row.state.has_read()).map(|row|row.key.clone()).collect();
        ready.iter().filter_map(|window|self.settle_deferred(window)).filter(|step|!matches!(step,ToolStep::Idle)).collect()
    }

    /// ⏸️ Whether a host abort of `window` waits on its row.
    pub fn abort_deferred(&self, window: &str) -> bool {
        self.position(window).is_ok_and(|index|self.windows[index].deferred.is_some())
    }

    /// 🧊️ Host cancel of every open scrub (a time-travel freeze): zero trace. Answers one `Aborted` step per scrub.
    pub fn abort_all(&mut self, reason: ToolAbortReason) -> Vec<ToolStep<M>> {
        let windows: Vec<semio_framework_value::SharedUtf8> = self.windows.iter().filter(|row|!row.state.is_empty()).map(|row|row.key.clone()).collect();
        windows.iter().map(|window| self.abort(window, None, reason)).collect()
    }

    /// 🪦️ Host cancel (`retired`) of the open scrub of every window `keep` refuses; their closed presses are forgotten.
    pub fn retain_windows(&mut self, keep: impl Fn(&str) -> bool) -> Vec<ToolStep<M>> {
        let retired: Vec<semio_framework_value::SharedUtf8> = self.windows.iter().filter(|row|!row.state.is_empty()&&!keep(&row.key)).map(|row|row.key.clone()).collect();
        let dropped = retired.iter().map(|window| self.abort(window, None, ToolAbortReason::Retired)).collect();
        for row in &mut self.windows{if !keep(&row.key){row.closed=None}};
        dropped
    }
}
//#endregion 🔖️Scrub


#[cfg(feature="testkit")]
impl<M:Clone> ScrubLedger<M>{pub fn reference_fork(&self)->Self{assert!(self.windows.iter().all(|row|!row.state.has_read()));Self{source_revision:self.source_revision,live_windows:self.live_windows,writing:false,windows:self.windows.iter().map(|row|ScrubWindow{key:row.key.clone(),closed:row.closed.clone(),deferred:row.deferred,state:if row.state.is_empty(){RetainedOriginalSlot::vacant()}else{RetainedOriginalSlot::new(row.state.get().clone())}}).collect()}}}


impl<M:Send+Sync+'static> ScrubLedger<M>{
 /// 🔎️ Locates the next original resident address without scanning preceding press slots.
 pub fn retained_window_at(&self,index:usize)->Option<(&semio_framework_value::SharedUtf8,RetainedOriginalSlotKey)>{self.windows.get(index).map(|row|(&row.key,row.state.key()))}
 pub fn next_retained_window(&self,after:Option<&str>)->Option<(&semio_framework_value::SharedUtf8,RetainedOriginalSlotKey)>{let index=after.map_or(0,|after|match self.position(after){Ok(index)=>index+1,Err(index)=>index});self.windows.get(index).map(|row|(&row.key,row.state.key()))}

 /// 🔗️ Captures the exact original authored state slot without cloning its entries.
 pub fn retained_read_key(&self,window:&str)->Option<RetainedOriginalSlotKey>{self.slot(window).filter(|slot|!slot.is_empty()).map(RetainedOriginalSlot::key)}
 pub fn retained_read_pending(&self,window:&str)->bool{self.slot(window).is_some_and(RetainedOriginalSlot::has_read)}
 pub fn retained_read(&self,window:&str,key:RetainedOriginalSlotKey)->Result<semio_framework_value::retained_clone::RetainedCloneRef<'_,ScrubState<M>>,semio_framework_value::ValueError>{self.slot(window).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original gesture source window absent"))?.borrow(key)}
 pub fn retained_read_return_demands(&self,window:&str,key:RetainedOriginalSlotKey,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.slot(window).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original gesture source window absent"))?.return_demands(key,body)}
}

#[path="🧵️original/🦀️.rs"]
mod original_write;
pub use original_write::{OriginalScrubRequest,OriginalScrubWrite,OriginalScrubLedgerClose};

#[cfg(test)]
mod writer_blocker_tests {
    use super::*;

    #[test]
    fn a_press_writer_that_cannot_be_admitted_names_who_blocks_it() {
        let mut ledger = ScrubLedger::<u8>::default();
        assert_eq!(ledger.writer_blocker("w"), "neither a writer nor a read holds the press slot");
        ledger.writing = true;
        assert_eq!(ledger.writer_blocker("w"), "another original writer holds the press ledger");
    }
}
