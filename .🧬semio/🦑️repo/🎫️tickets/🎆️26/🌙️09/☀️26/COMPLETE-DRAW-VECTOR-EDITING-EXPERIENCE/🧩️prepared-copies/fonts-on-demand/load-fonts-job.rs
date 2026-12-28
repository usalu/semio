//! ⏬️ Fetches on-demand fonts from the blob store, one verified blob per request: the retained `loadFonts` job, and the same
//! loader for an export that has to wait for a font.
use crate::{load_fonts, DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_FONTS_PUBLICATION_CONTRACTS, DRAWING_FONTS_TOOL_IDS};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_replication::{address_text, parse_address_text, ByteReference, ByteTreeKind, ByteTreeReader};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::host::blob_port::{BlobOrder, BlobTransfer};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::ArtifactApp;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_scene::text::on_demand::{self, OnDemandFont, OnDemandState};
use semio_ui_locale::LocalizedLabel;
use std::collections::VecDeque;

/// 🔌️ Reads the typed payload out of the owning app's command, so the app's command enum stays outside this crate.
pub type FontsExtractor = for<'a> fn(&'a dyn std::any::Any) -> Option<&'a load_fonts::LoadFonts>;

const CLOSE_BODY_BYTES: usize = 65_536;

macro_rules! progress {
    ($($percent:literal)*) => { [$(concat!("{\"en\":\"Loading a font: ", $percent, " %\",\"de\":\"Eine Schrift wird geladen: ", $percent, " %\"}").as_bytes()),*] };
}
/// 📶️ The progress line of each tenth.
const PROGRESS: [&[u8]; 11] = progress!("0" "10" "20" "30" "40" "50" "60" "70" "80" "90" "100");

/// 🚦️ What one step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontStep {
    Waiting,
    Advanced,
    Done,
}

/// 🚚️ Reads the byte tree of each wanted font through the blob port and hands the verified bytes to the host's fonts.
pub struct FontLoad {
    instance: u32,
    queue: VecDeque<&'static OnDemandFont>,
    current: Option<(&'static OnDemandFont, ByteTreeReader)>,
    read: u64,
    total: u64,
    transfer: BlobTransfer,
    checked: bool,
    failed: Vec<&'static str>,
}

impl FontLoad {
    pub fn new(instance: u32, fonts: Vec<&'static OnDemandFont>) -> Self {
        let total = fonts.iter().map(|font| font.byte_size).sum();
        Self { instance, queue: fonts.into(), current: None, read: 0, total, transfer: BlobTransfer::default(), checked: false, failed: Vec::new() }
    }

    /// 📶️ The progress line of the bytes read so far.
    pub fn progress(&self) -> &'static [u8] {
        PROGRESS[(self.read.saturating_mul(10) / self.total.max(1)).min(10) as usize]
    }

    /// 🕳️ The fonts that could not be fetched.
    pub fn failed(&self) -> &[&'static str] {
        &self.failed
    }

    /// ⏳️ The fonts still being fetched.
    pub fn open(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.current.iter().map(|(font, _)| font.family).chain(self.queue.iter().map(|font| font.family))
    }

    fn refuse(&mut self, family: &'static str) {
        on_demand::with_host(|host| host.fail(family));
        self.failed.push(family);
    }

    /// 👣️ One bounded action: advance the request in flight or issue the next one.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<FontStep, OriginalTurnFailure> {
        let host = semio_plugin::reactor::host_for_instance(self.instance);
        if !self.transfer.is_idle() {
            if self.checked {
                self.transfer.close(&host, cx)?;
                return Ok(FontStep::Advanced);
            }
            if !self.transfer.settle(cx)? {
                return Ok(if self.transfer.waiting() { FontStep::Waiting } else { FontStep::Advanced });
            }
            self.checked = true;
            let Some((font, reader)) = self.current.as_mut() else { return Ok(FontStep::Advanced) };
            let family = font.family;
            let chunk = reader.next().map_or(0, |link| match link.kind {
                ByteTreeKind::Chunk { bytes } => u64::from(bytes),
                ByteTreeKind::Node { .. } => 0,
            });
            let accepted = matches!(self.transfer.reply(), Some(Ok(bytes)) if reader.accept(bytes).is_ok());
            if accepted {
                self.read += chunk;
            } else {
                self.current = None;
                self.refuse(family);
            }
            return Ok(FontStep::Advanced);
        }
        self.checked = false;
        match self.current.as_ref().map(|(_, reader)| reader.next()) {
            Some(Some(link)) => {
                let mut hash = Some(address_text(&link.hash));
                self.transfer.send(&host, BlobOrder::Load { hash: &mut hash }, cx)?;
                return Ok(FontStep::Advanced);
            }
            Some(None) => {
                if let Some((font, reader)) = self.current.take() {
                    let ready = reader.into_bytes().is_some_and(|bytes| on_demand::with_host(|host| host.hold(font, bytes)) == OnDemandState::Ready);
                    if !ready {
                        self.refuse(font.family);
                    }
                }
            }
            None => {
                let Some(font) = self.queue.pop_front() else { return Ok(FontStep::Done) };
                match parse_address_text(font.root).and_then(|root| ByteTreeReader::new(&ByteReference { root, byte_size: font.byte_size }).ok()) {
                    Some(reader) => self.current = Some((font, reader)),
                    None => self.refuse(font.family),
                }
            }
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(FontStep::Advanced)
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let demand = self.transfer.close_demand(body)?;
        Ok(RetirementDemand { depth: demand.depth.max(1), ..demand })
    }

    /// 🛑️ One funded action toward a droppable loader; `true` once no request is held.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.transfer.is_idle() {
            return self.transfer.close(&semio_plugin::reactor::host_for_instance(self.instance), cx);
        }
        Ok(true)
    }
}

/// 🗣️ The notice of a font that could not be fetched, in the view's language; without a view both are said, none is assumed.
fn unloaded(family: &str, view: Option<&semio_plugin::ViewModel>) -> String {
    let en = format!("{family} could not be loaded; its characters stay boxes. Select the text and choose Load the font again.");
    let de = format!("{family} konnte nicht geladen werden; die Zeichen bleiben Kästchen. Wähle den Text aus und dann „Schrift erneut laden“.");
    match view {
        Some(view) => LocalizedLabel::native(&en, &de).resolve(view.terminology, view.locale).to_owned(),
        None => [en, de].join("\n"),
    }
}

pub struct Work {
    extract: FontsExtractor,
    load: Option<FontLoad>,
    complete: bool,
}

impl Work {
    pub fn new(extract: FontsExtractor) -> Self {
        Self { extract, load: None, complete: false }
    }
}

impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> ArtifactCommandWork<A> for Work
where
    A::Command: 'static,
{
    fn tool_id(&self) -> &'static str {
        "loadFonts"
    }

    fn extent(&self, command: &A::Command, _snapshot: &A::Snapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (!self.complete && (self.extract)(command).is_some()).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if self.complete || cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "drawing font loading is cancelled or terminal").into());
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "fonts", preview: b"" });
        }
        let Some(load) = self.load.as_mut() else {
            let retry = (self.extract)(input.command).is_some_and(|payload| payload.retry == Some(true));
            let fonts = on_demand::with_host(|host| {
                if retry {
                    host.retry();
                }
                host.begin()
            });
            let load = FontLoad::new(input.operation.app_instance_id, fonts);
            let preview = load.progress();
            self.load = Some(load);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(ArtifactCommandWorkStep::Progress { stage: "fonts", preview });
        };
        Ok(match load.step(cx)? {
            FontStep::Waiting => ArtifactCommandWorkStep::Pending { stage: "fonts", preview: b"" },
            FontStep::Advanced => ArtifactCommandWorkStep::Progress { stage: "fonts", preview: load.progress() },
            FontStep::Done => {
                let view = input.context.and_then(|context| context.view_state.as_deref());
                let mut emit = semio_plugin::Emit::default();
                emit.depends = semio_plugin::PublicationDependency::Nothing;
                for family in load.failed() {
                    emit.effects.push(semio_plugin::Effect::Notify { message: unloaded(family, view) });
                }
                self.complete = true;
                ArtifactCommandWorkStep::Complete(emit)
            }
        })
    }

    fn begin_close(&mut self) {
        if self.complete {
            return;
        }
        if let Some(load) = self.load.as_ref() {
            on_demand::with_host(|host| load.open().for_each(|family| host.fail(family)));
        }
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(load) = self.load.as_mut() {
            if !load.close(cx)? {
                return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: Default::default() });
            }
            self.load = None;
        }
        Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.load.as_ref().map_or(Ok(0), |load| Ok(load.close_demand(CLOSE_BODY_BYTES)?.copy_bytes))
    }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> {
        self.load.as_ref().map_or(Ok(0), |load| Ok(load.close_demand(body)?.capacity_bytes))
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.load.as_ref().map_or(Ok(0), |load| Ok(load.close_demand(CLOSE_BODY_BYTES)?.release_bytes))
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        self.load.as_ref().map_or(Ok(0), |load| Ok(load.close_demand(CLOSE_BODY_BYTES)?.depth))
    }
    fn terminal_is_empty(&self) -> bool {
        self.load.is_none()
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
}

pub struct DrawingFontsCommandJobFactory<A> {
    keys: Vec<semio_framework::ToolFactoryKey>,
    app: std::marker::PhantomData<fn() -> A>,
}

impl<A> DrawingFontsCommandJobFactory<A> {
    pub fn new(controller: &str) -> Self {
        Self { keys: vec![semio_framework::ToolFactoryKey::new(controller, "loadFonts")], app: std::marker::PhantomData }
    }
}

impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> semio_framework::ToolJobFactory for DrawingFontsCommandJobFactory<A>
where
    A::Command: 'static,
{
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<A>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<A>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        DRAWING_BOUNDED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(4_096, 4_096, 1, 262_144, 7_500, 1, 1)
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 4096, checkpoint_resume: false);
}

impl<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>> semio_plugin::ArtifactOwnedToolJobFactory for DrawingFontsCommandJobFactory<A>
where
    A::Command: 'static,
{
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = DRAWING_FONTS_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = DRAWING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = DRAWING_FONTS_PUBLICATION_CONTRACTS;
}

pub fn build<A: ArtifactApp<Snapshot = DrawingSnapshot, Mutation = DrawingMutation>>(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<A>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>, command_id: fn(&A::Command) -> &'static str, extract: FontsExtractor) -> Result<bool, semio_plugin::__job::OriginalTurnFailure>
where
    A::Command: 'static,
{
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, command_id, 4096, 4096, false, move |_| Work::new(extract))
}
