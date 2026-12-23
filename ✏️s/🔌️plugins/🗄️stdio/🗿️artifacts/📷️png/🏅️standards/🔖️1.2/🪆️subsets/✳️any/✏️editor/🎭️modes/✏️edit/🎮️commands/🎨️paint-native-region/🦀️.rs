//! 🎨️ Checked, cancellable native PNG sample painting.

use super::{PngEditCommand, PngEditor, PngNativeEditCommand};
use crate::schema::operations::{validate_native_paint_target, owned_validation::PngOwnedValidationWork};
use crate::schema::snapshot::{PngNativePaint,PngNativeProfile,PngRegion};
use crate::schema::mutations::{PaintNativeSamplesMutation, PngMutation};
use crate::schema::snapshot::PngSnapshot;
use semio_framework_job::InteractiveJobCloseStep;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedWorkCapacity};
use semio_plugin::{ActionArgDef, ActionKind, CommandDefinition, ArgSchema, EditorApp, Emit, Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;

pub const INDEXED_ACTION_ID: &str = "paint-index-region";
pub const GRAYSCALE_ACTION_ID: &str = "paint-grayscale-region";
pub const GRAYSCALE_ALPHA_ACTION_ID: &str = "paint-grayscale-alpha-region";
pub const RGB_ACTION_ID: &str = "paint-rgb-native-region";
pub const RGBA_ACTION_ID: &str = "paint-rgba-native-region";
pub const ACTION_IDS: &[&str] = &[INDEXED_ACTION_ID, GRAYSCALE_ACTION_ID, GRAYSCALE_ALPHA_ACTION_ID, RGB_ACTION_ID, RGBA_ACTION_ID];
pub const PAYLOAD_SCHEMA: &str = "s.stdio.png.command.paint-native-region.v1";
pub const MAXIMUM_RAW_BYTES: usize = 8_192;
pub const CAPACITY: ArtifactRetainedWorkCapacity = ArtifactRetainedWorkCapacity::for_invertible_items(128);

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PaintNativeRegion {
    pub region: PngRegion,
    pub paint: PngNativePaint,
}

fn fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

fn argument<'a>(args: Option<&'a semio_framework_value::DslValue>, name: &str) -> Option<&'a semio_framework_value::DslValue> {
    let Some(semio_framework_value::DslValue::Object(fields)) = args else { return None };
    fields.iter().find(|(key, _)| key == name).map(|(_, value)| value)
}

fn integer(args: Option<&semio_framework_value::DslValue>, name: &'static str, maximum: u64) -> Result<u64, Fault> {
    let value = argument(args, name).ok_or_else(|| fault("stdio.png.native-region.missing-argument", format!("Missing {name}")))?;
    let semio_framework_value::DslValue::Number(number) = value else { return Err(fault("stdio.png.native-region.invalid-argument", format!("{name} must be an integer"))); };
    let value = number.as_u64().ok_or_else(|| fault("stdio.png.native-region.invalid-argument", format!("{name} must be a non-negative integer")))?;
    (value <= maximum).then_some(value).ok_or_else(|| fault("stdio.png.native-region.invalid-argument", format!("{name} exceeds {maximum}")))
}

impl PaintNativeRegion {
    pub fn from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Self, Fault> {
        let width = integer(args, "width", u32::MAX.into())? as u32;
        let height = integer(args, "height", u32::MAX.into())? as u32;
        if width == 0 || height == 0 { return Err(fault("stdio.png.native-region.empty", "Native sample region must be nonempty")); }
        let region = PngRegion {
            x: integer(args, "x", u32::MAX.into())? as u32,
            y: integer(args, "y", u32::MAX.into())? as u32,
            width,
            height,
        };
        let sample = |name| integer(args, name, u16::MAX.into()).map(|value| value as u16);
        let paint = match action {
            INDEXED_ACTION_ID => PngNativePaint::indexed(sample("index")?),
            GRAYSCALE_ACTION_ID => PngNativePaint::grayscale(sample("gray")?),
            GRAYSCALE_ALPHA_ACTION_ID => PngNativePaint::grayscale_alpha(sample("gray")?, sample("alpha")?),
            RGB_ACTION_ID => PngNativePaint::rgb(sample("red")?, sample("green")?, sample("blue")?),
            RGBA_ACTION_ID => PngNativePaint::rgba(sample("red")?, sample("green")?, sample("blue")?, sample("alpha")?),
            _ => return Err(fault("stdio.png.native-region.unknown-action", format!("Unknown native PNG paint action {action}"))),
        };
        Ok(Self { region, paint })
    }

    fn validate(&self, snapshot: &PngSnapshot) -> Result<usize, Fault> {
        validate_native_paint_target(snapshot, self.region, self.paint).map_err(|message| fault("stdio.png.native-region.invalid", message))
    }
}

fn integer_arg(id: &'static str, en: &'static str, de: &'static str, minimum: f64, maximum: f64, default: u32) -> ActionArgDef {
    let mut argument = ActionArgDef::number(id, LocalizedLabel::native(en, de)).required().default_value(&default);
    if let ArgSchema::Number { min, max, step, integer, .. } = &mut argument.schema {
        *min = Some(minimum); *max = Some(maximum); *step = Some(1.0); *integer = true;
    }
    argument
}

fn region_args() -> Vec<ActionArgDef> {
    vec![
        integer_arg("x", "Left (x)", "Links (x)", 0.0, u32::MAX as f64, 0),
        integer_arg("y", "Top (y)", "Oben (y)", 0.0, u32::MAX as f64, 0),
        integer_arg("width", "Width", "Breite", 1.0, u32::MAX as f64, 1),
        integer_arg("height", "Height", "Höhe", 1.0, u32::MAX as f64, 1),
    ]
}

fn sample_arg(id: &'static str, en: &'static str, de: &'static str, default: u32) -> ActionArgDef {
    integer_arg(id, en, de, 0.0, u16::MAX as f64, default)
}

fn command(id: &'static str, en: &'static str, de: &'static str, samples: Vec<ActionArgDef>) -> CommandDefinition {
    let mut args = region_args(); args.extend(samples);
    CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args)
}

pub fn commands() -> Vec<CommandDefinition> {
    vec![
        command(INDEXED_ACTION_ID, "Paint Palette Index Region", "Palettenindexbereich malen", vec![sample_arg("index", "Palette index", "Palettenindex", 0)]).describe(LocalizedLabel::native("Paints a rectangle of a palette image with one palette index, keeping the palette and the bit packing unchanged.", "Füllt ein Rechteck eines Palettenbildes mit einem Palettenindex und lässt Palette und Bitpackung unverändert.")),
        command(GRAYSCALE_ACTION_ID, "Paint Grayscale Region", "Graustufenbereich malen", vec![sample_arg("gray", "Gray sample", "Grauwert", 0)]).describe(LocalizedLabel::native("Paints a rectangle of a grayscale image with one gray sample at the native bit depth of the file.", "Füllt ein Rechteck eines Graustufenbildes mit einem Grauwert in der ursprünglichen Bittiefe der Datei.")),
        command(GRAYSCALE_ALPHA_ACTION_ID, "Paint Grayscale Alpha Region", "Graustufen-Alpha-Bereich malen", vec![sample_arg("gray", "Gray sample", "Grauwert", 0), sample_arg("alpha", "Alpha sample", "Alphawert", u8::MAX.into())]).describe(LocalizedLabel::native("Paints a rectangle of a grayscale image with transparency with one gray and one alpha sample at native precision.", "Füllt ein Rechteck eines Graustufenbildes mit Transparenz mit einem Grauwert und einem Alphawert in nativer Genauigkeit.")),
        command(RGB_ACTION_ID, "Paint Native RGB Region", "Nativen RGB-Bereich malen", vec![sample_arg("red", "Red sample", "Rotwert", 0), sample_arg("green", "Green sample", "Grünwert", 0), sample_arg("blue", "Blue sample", "Blauwert", 0)]).describe(LocalizedLabel::native("Paints a rectangle of a truecolor image with the given red, green and blue samples at native precision.", "Füllt ein Rechteck eines Echtfarbenbildes mit den angegebenen Rot-, Grün- und Blauwerten in nativer Genauigkeit.")),
        command(RGBA_ACTION_ID, "Paint Native RGBA Region", "Nativen RGBA-Bereich malen", vec![sample_arg("red", "Red sample", "Rotwert", 0), sample_arg("green", "Green sample", "Grünwert", 0), sample_arg("blue", "Blue sample", "Blauwert", 0), sample_arg("alpha", "Alpha sample", "Alphawert", u8::MAX.into())]).describe(LocalizedLabel::native("Paints a rectangle of a truecolor image with transparency with the given red, green, blue and alpha samples.", "Füllt ein Rechteck eines Echtfarbenbildes mit Transparenz mit den angegebenen Rot-, Grün-, Blau- und Alphawerten.")),
    ]
}

pub fn action_id(profile: PngNativeProfile) -> &'static str {
    match profile {
        PngNativeProfile::Indexed => INDEXED_ACTION_ID,
        PngNativeProfile::Grayscale => GRAYSCALE_ACTION_ID,
        PngNativeProfile::GrayscaleAlpha => GRAYSCALE_ALPHA_ACTION_ID,
        PngNativeProfile::Rgb => RGB_ACTION_ID,
        PngNativeProfile::Rgba => RGBA_ACTION_ID,
    }
}

pub struct PaintNativeRegionWork {
    tool_id: &'static str,
    reader: Option<std::sync::Arc<PngSnapshot>>,
    validation: PngOwnedValidationWork,
    retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    complete: bool,
    closing: bool,
}

impl PaintNativeRegionWork {
    pub fn new(tool_id: &'static str) -> Self { Self { tool_id, reader: None, validation: PngOwnedValidationWork::default(), retirement: None, complete: false, closing: false } }
}

impl ArtifactCommandWork<EditorApp<PngEditor>> for PaintNativeRegionWork {
    fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn extent(&self, command: &PngEditCommand, snapshot: &PngSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<PngEditor>>>) -> Option<usize> {
        let PngEditCommand::Native(PngNativeEditCommand::PaintNativeRegion(command)) = command else { return None };
        if action_id(command.paint.profile) != self.tool_id { return None; }
        CAPACITY.rows_for_items(command.validate(snapshot).ok()?.min(CAPACITY.invertible_items()).max(1))
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<PngEditor>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<PngMutation>(), depth: 1, ..Default::default() })
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<PngEditor>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<PngEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.closing || self.complete { return Err(fault("stdio.png.native-region.work-closed", "Native PNG paint work is already closed")); }
        let PngEditCommand::Native(PngNativeEditCommand::PaintNativeRegion(command)) = input.command else { return Err(fault("stdio.png.native-region.route-mismatch", "Native PNG paint work received another command")); };
        if action_id(command.paint.profile) != self.tool_id { return Err(fault("stdio.png.native-region.route-mismatch", "Native PNG paint action and profile differ")); }
        if cx.is_cancelled() {return Err(fault("stdio.png.native-region.cancelled", "Native PNG paint was cancelled"));}
        let reader=input.snapshot_owner.ok_or_else(||fault("stdio.png.native-region.reader", "Native paint requires an immutable snapshot reader"))?;
        if let Some(previous)=self.reader.as_ref() {
            if !std::sync::Arc::ptr_eq(previous,reader) {return Err(fault("stdio.png.native-region.reader-drift", "Native paint source reader changed"));}
        } else {
            command.validate(reader)?;
            self.reader=Some(std::sync::Arc::clone(reader));
        }
        while !cx.should_yield() {
            if cx.is_cancelled() {return Err(fault("stdio.png.native-region.cancelled", "Native PNG paint was cancelled"));}
            let grant=semio_framework_value::retained_clone::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_depth:64, maximum_release_bytes: 4096 };
            let (done,progress)=self.validation.advance(reader,None,grant).map_err(|message|fault("stdio.png.native-region.work",message))?;
            cx.consume_fuel(progress.copied_items as u64);
            if done {
                let revision=self.validation.revision().ok_or_else(||fault("stdio.png.native-region.revision", "Native paint source revision is incomplete"))?;
                self.complete=true;
                return Ok(ArtifactCommandWorkStep::Complete(Emit::mutations(vec![PngMutation::PaintNativeSamples(PaintNativeSamplesMutation{revision,region:command.region,paint:command.paint})])));
            }
        }
        Ok(ArtifactCommandWorkStep::Progress{stage:"png-native-region-intent",preview:br#"{"en":"Preparing PNG paint intent","de":"PNG-Malabsicht wird vorbereitet"}"#})
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) {
        self.closing=true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::retained_clone::RetainedCloneProgress;
        if !self.closing {return Ok(InteractiveJobCloseStep::Blocked);}
        let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        if demand == semio_framework_value::RetirementDemand::default() {return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() });}
        semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {
            use semio_framework_value::RetainedCloneStep;
            let grant = effect.grant();
            let progress = if self.retirement.is_some() {
                match store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement, grant.maximum_copy_bytes, effect) {
                    semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result?.progress(),
                    semio_framework_value::RetainedWorkPoll::Pending { .. } => RetainedCloneProgress::default(),
                }
            } else {
                store::os_store::snapshot_read::artifact_retirement_admit_shared_lease(&mut self.reader, &mut self.retirement, effect).result?.progress()
            };
            Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.depth) }

    fn terminal_is_empty(&self) -> bool {self.closing&&self.reader.is_none()&&self.retirement.is_none()}
}

impl PaintNativeRegionWork {
    fn close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        if self.reader.is_some() { return store::os_store::snapshot_read::artifact_retirement_shared_lease_birth_demands(&self.reader); }
        Ok(Default::default())
    }
}

