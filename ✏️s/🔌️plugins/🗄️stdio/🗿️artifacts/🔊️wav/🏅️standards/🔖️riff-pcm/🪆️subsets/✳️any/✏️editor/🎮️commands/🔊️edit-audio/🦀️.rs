//! 🔊️ Revision-guarded natural WAV sample, frame, channel, and format editing.

use super::{WavEditCommand, WavEditor};
use crate::standards::riff_pcm::subsets::any::schema::mutations::{patch_data,set_fmt,WavMutation};

use crate::standards::riff_pcm::subsets::any::schema::snapshot::{WavData, WavFmt, WavSnapshot};
use semio_framework_job::InteractiveJobCloseStep;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedWorkCapacity};
use semio_plugin::ActionArgDef;
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::ActionKind;
use semio_plugin::ArgSchema;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_stdio_contract::editing::RetainedBytesCopy;

pub const SET_SAMPLE_ACTION_ID: &str = "set-cell";
pub const INSERT_FRAME_ACTION_ID: &str = "insert-frame";
pub const INSERT_CHANNEL_ACTION_ID: &str = "insert-channel";
pub const SET_SAMPLE_RATE_ACTION_ID: &str = "set-sample-rate";
pub const CUT_FRAMES_ACTION_ID: &str = "cut-frames";
pub const PAYLOAD_SCHEMA: &str = "s.stdio.wav.command.edit-audio.v1";
pub const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
pub const MAXIMUM_RAW_BYTES: usize = 8_192;
pub const PATCH_PAYLOAD_BYTES: usize = 16_384;
pub const CAPACITY: ArtifactRetainedWorkCapacity = ArtifactRetainedWorkCapacity::for_invertible_items(128);
pub const TOOL_IDS: &[&str] = &[
    SET_SAMPLE_ACTION_ID,
    semio_s_artifact_stdio_contract::ADD_TABLE_ROW_ACTION_ID,
    INSERT_FRAME_ACTION_ID,
    semio_s_artifact_stdio_contract::REMOVE_TABLE_ROW_ACTION_ID,
    semio_s_artifact_stdio_contract::ADD_TABLE_COLUMN_ACTION_ID,
    INSERT_CHANNEL_ACTION_ID,
    semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID,
    SET_SAMPLE_RATE_ACTION_ID,
    CUT_FRAMES_ACTION_ID,
];

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum EditAudio {
    SetSample { frame: u32, channel: u32, revision: String, value: String },
    AppendFrame { revision: String },
    InsertFrame { frame: u32, revision: String },
    RemoveFrame { frame: u32, revision: String },
    AppendChannel { revision: String },
    InsertChannel { channel: u32, revision: String },
    RemoveChannel { channel: u32, revision: String },
    SetSampleRate { revision: String, value: String },
    CutFrames { revision: String, value: String },
}

fn fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

pub fn from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<EditAudio, Fault> {
    let revision = || semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "revision");
    match action {
        SET_SAMPLE_ACTION_ID => {
            let edit = semio_s_artifact_stdio_contract::window_kit_revisioned_cell_edit(args)?;
            Ok(EditAudio::SetSample { frame: edit.row, channel: edit.column, revision: edit.revision, value: edit.value })
        }
        semio_s_artifact_stdio_contract::ADD_TABLE_ROW_ACTION_ID => Ok(EditAudio::AppendFrame { revision: revision()? }),
        INSERT_FRAME_ACTION_ID => Ok(EditAudio::InsertFrame { frame: semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "row")?, revision: revision()? }),
        semio_s_artifact_stdio_contract::REMOVE_TABLE_ROW_ACTION_ID => Ok(EditAudio::RemoveFrame { frame: semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "row")?, revision: revision()? }),
        semio_s_artifact_stdio_contract::ADD_TABLE_COLUMN_ACTION_ID => Ok(EditAudio::AppendChannel { revision: revision()? }),
        INSERT_CHANNEL_ACTION_ID => Ok(EditAudio::InsertChannel { channel: semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "column")?, revision: revision()? }),
        semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID => Ok(EditAudio::RemoveChannel { channel: semio_s_artifact_stdio_contract::window_kit_required_index_argument(args, "column")?, revision: revision()? }),
        SET_SAMPLE_RATE_ACTION_ID => Ok(EditAudio::SetSampleRate { revision: revision()?, value: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")? }),
        CUT_FRAMES_ACTION_ID => Ok(EditAudio::CutFrames { revision: revision()?, value: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")? }),
        _ => Err(fault("stdio.wav.audio-action", format!("unknown WAV audio action {action}"))),
    }
}

pub fn action_id(command: &EditAudio) -> &'static str {
    match command {
        EditAudio::SetSample { .. } => SET_SAMPLE_ACTION_ID,
        EditAudio::AppendFrame { .. } => semio_s_artifact_stdio_contract::ADD_TABLE_ROW_ACTION_ID,
        EditAudio::InsertFrame { .. } => INSERT_FRAME_ACTION_ID,
        EditAudio::RemoveFrame { .. } => semio_s_artifact_stdio_contract::REMOVE_TABLE_ROW_ACTION_ID,
        EditAudio::AppendChannel { .. } => semio_s_artifact_stdio_contract::ADD_TABLE_COLUMN_ACTION_ID,
        EditAudio::InsertChannel { .. } => INSERT_CHANNEL_ACTION_ID,
        EditAudio::RemoveChannel { .. } => semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID,
        EditAudio::SetSampleRate { .. } => SET_SAMPLE_RATE_ACTION_ID,
        EditAudio::CutFrames { .. } => CUT_FRAMES_ACTION_ID,
    }
}

fn revision(command: &EditAudio) -> &str {
    match command {
        EditAudio::SetSample { revision, .. }
        | EditAudio::AppendFrame { revision }
        | EditAudio::InsertFrame { revision, .. }
        | EditAudio::RemoveFrame { revision, .. }
        | EditAudio::AppendChannel { revision }
        | EditAudio::InsertChannel { revision, .. }
        | EditAudio::RemoveChannel { revision, .. }
        | EditAudio::SetSampleRate { revision, .. }
        | EditAudio::CutFrames { revision, .. } => revision,
    }
}

fn sample_len(data: &WavData) -> usize {
    match data {
        WavData::Pcm16(values) => values.len(),
        WavData::Pcm8(values) | WavData::Raw(values) => values.len(),
        WavData::Float32(values) => values.len(),
    }
}

fn sample_bytes(data: &WavData) -> Option<usize> {
    match data {
        WavData::Pcm8(_) => Some(1),
        WavData::Pcm16(_) => Some(2),
        WavData::Float32(_) => Some(4),
        WavData::Raw(_) => None,
    }
}

fn empty(data: &WavData) -> WavData {
    match data {
        WavData::Pcm8(_) => WavData::Pcm8(Vec::new()),
        WavData::Pcm16(_) => WavData::Pcm16(Vec::new()),
        WavData::Float32(_) => WavData::Float32(Vec::new()),
        WavData::Raw(_) => WavData::Raw(Vec::new()),
    }
}

fn zeros(data: &WavData, len: usize) -> WavData {
    match data {
        WavData::Pcm8(_) => WavData::Pcm8(vec![128; len]),
        WavData::Pcm16(_) => WavData::Pcm16(vec![0; len]),
        WavData::Float32(_) => WavData::Float32(vec![0.0; len]),
        WavData::Raw(_) => WavData::Raw(Vec::new()),
    }
}

#[derive(Clone, Copy, Debug)]
enum SampleValue {
    Pcm8(u8),
    Pcm16(i16),
    Float32(f32),
}

impl SampleValue {
    fn data(self) -> WavData {
        match self {
            Self::Pcm8(value) => WavData::Pcm8(vec![value]),
            Self::Pcm16(value) => WavData::Pcm16(vec![value]),
            Self::Float32(value) => WavData::Float32(vec![value]),
        }
    }
}

fn one_sample(data: &WavData, value: &str) -> Result<SampleValue, Fault> {
    match data {
        WavData::Pcm8(_) => value.parse::<u8>().map(SampleValue::Pcm8).map_err(|_| fault("stdio.wav.sample-range", "PCM8 sample must be an integer from 0 through 255")),
        WavData::Pcm16(_) => value.parse::<i16>().map(SampleValue::Pcm16).map_err(|_| fault("stdio.wav.sample-range", "PCM16 sample must be an integer from -32768 through 32767")),
        WavData::Float32(_) => {
            let value = value.parse::<f32>().map_err(|_| fault("stdio.wav.sample-range", "Float32 sample must be numeric"))?;
            value.is_finite().then_some(SampleValue::Float32(value)).ok_or_else(|| fault("stdio.wav.sample-range", "Float32 sample must be finite"))
        }
        WavData::Raw(_) => Err(fault("stdio.wav.raw-samples", "Raw WAV payloads do not have a safe frame or channel interpretation")),
    }
}

fn rewrite_channels(data: &WavData, start_frame: usize, frame_count: usize, old_channels: usize, channel: usize, insert: bool) -> WavData {
    macro_rules! rewrite {
        ($values:expr, $zero:expr, $variant:ident) => {{
            let source = &$values[start_frame * old_channels..(start_frame + frame_count) * old_channels];
            let mut output = Vec::with_capacity(if insert { frame_count * (old_channels + 1) } else { frame_count * (old_channels - 1) });
            for frame in source.chunks_exact(old_channels) {
                if insert {
                    output.extend_from_slice(&frame[..channel]);
                    output.push($zero);
                    output.extend_from_slice(&frame[channel..]);
                } else {
                    output.extend_from_slice(&frame[..channel]);
                    output.extend_from_slice(&frame[channel + 1..]);
                }
            }
            WavData::$variant(output)
        }};
    }
    match data {
        WavData::Pcm8(values) => rewrite!(values, 128, Pcm8),
        WavData::Pcm16(values) => rewrite!(values, 0, Pcm16),
        WavData::Float32(values) => rewrite!(values, 0.0, Float32),
        WavData::Raw(_) => WavData::Raw(Vec::new()),
    }
}

pub(crate) fn coherent_audio(snapshot: &WavSnapshot) -> Result<(usize, usize, usize), Fault> {
    let bytes = sample_bytes(&snapshot.data).ok_or_else(|| fault("stdio.wav.raw-samples", "Raw WAV payloads remain editable in Details but cannot be addressed as sample frames"))?;
    let channels = usize::from(snapshot.fmt.channels);
    if channels == 0 {
        return Err(fault("stdio.wav.zero-channels", "WAV channel count must be positive"));
    }
    let len = sample_len(&snapshot.data);
    if len % channels != 0 {
        return Err(fault("stdio.wav.partial-frame", format!("WAV has {len} samples, which is not divisible by {channels} channels")));
    }
    let expected_format = match &snapshot.data {
        WavData::Float32(_) => 3,
        WavData::Pcm8(_) | WavData::Pcm16(_) => 1,
        WavData::Raw(_) => unreachable!(),
    };
    let expected_bits = (bytes * 8) as u16;
    let expected_block_align = channels.checked_mul(bytes).and_then(|value| u16::try_from(value).ok()).ok_or_else(|| fault("stdio.wav.block-align-overflow", "WAV channel layout exceeds the u16 block alignment"))?;
    let expected_byte_rate =
        snapshot.fmt.sample_rate.checked_mul(u32::from(expected_block_align)).filter(|_| snapshot.fmt.sample_rate > 0).ok_or_else(|| fault("stdio.wav.byte-rate-overflow", "WAV sample rate and channel layout exceed the u32 byte rate"))?;
    if snapshot.fmt.audio_format != expected_format || snapshot.fmt.bits_per_sample != expected_bits || snapshot.fmt.block_align != expected_block_align || snapshot.fmt.byte_rate != expected_byte_rate {
        return Err(fault("stdio.wav.format-data-mismatch", "Natural sample editing requires format metadata matching the typed data and channel layout"));
    }
    Ok((channels, len / channels, bytes))
}

#[derive(Clone, Copy, Debug)]
struct FormatUpdate {
    channels: u16,
    sample_rate: u32,
    block_align: u16,
    byte_rate: u32,
}

fn updated_format(channels: usize, sample_bytes: usize, sample_rate: u32) -> Result<FormatUpdate, Fault> {
    if sample_rate == 0 {
        return Err(fault("stdio.wav.sample-rate", "Sample rate must be a positive integer in Hz"));
    }
    let block_align = channels.checked_mul(sample_bytes).and_then(|value| u16::try_from(value).ok()).ok_or_else(|| fault("stdio.wav.block-align-overflow", "WAV channel layout exceeds the u16 block alignment"))?;
    let byte_rate = sample_rate.checked_mul(u32::from(block_align)).ok_or_else(|| fault("stdio.wav.byte-rate-overflow", "WAV sample rate and channel layout exceed the u32 byte rate"))?;
    Ok(FormatUpdate { channels: u16::try_from(channels).map_err(|_| fault("stdio.wav.channel-overflow", "WAV channel count exceeds u16"))?, sample_rate, block_align, byte_rate })
}

fn build_fmt(source: &WavFmt, update: FormatUpdate, ext: Option<Vec<u8>>) -> WavFmt {
    WavFmt { audio_format: source.audio_format, channels: update.channels, sample_rate: update.sample_rate, byte_rate: update.byte_rate, block_align: update.block_align, bits_per_sample: source.bits_per_sample, ext }
}

#[derive(Clone, Debug)]
enum PlanKind {
    SetSample { index: usize, value: SampleValue },
    InsertSamples { index: usize, count: usize, chunk: usize },
    RemoveSamples { index: usize, count: usize, chunk: usize },
    RewriteChannels { channel: usize, old_channels: usize, frame_count: usize, frames_per_chunk: usize, chunks: usize, insert: bool, format: FormatUpdate },
    SetFormat(FormatUpdate),
}

#[derive(Clone, Debug)]
struct AudioPlan {
    kind: PlanKind,
    items: usize,
}

impl AudioPlan {
    fn new(command: &EditAudio, snapshot: &WavSnapshot) -> Result<Self, Fault> {
        let (channels, frames, bytes) = coherent_audio(snapshot)?;
        let samples_per_chunk = (PATCH_PAYLOAD_BYTES / bytes).max(1);
        let kind = match command {
            EditAudio::SetSample { frame, channel, value, .. } => {
                let frame = *frame as usize;
                let channel = *channel as usize;
                if frame >= frames || channel >= channels {
                    return Err(fault("stdio.wav.sample-stale", format!("Sample {frame},{channel} is outside {frames} frames and {channels} channels")));
                }
                PlanKind::SetSample { index: frame * channels + channel, value: one_sample(&snapshot.data, value)? }
            }
            EditAudio::AppendFrame { .. } => PlanKind::InsertSamples { index: frames * channels, count: channels, chunk: samples_per_chunk },
            EditAudio::InsertFrame { frame, .. } => {
                let frame = *frame as usize;
                if frame > frames {
                    return Err(fault("stdio.wav.frame-stale", format!("Frame {frame} is outside insertion range 0..={frames}")));
                }
                PlanKind::InsertSamples { index: frame * channels, count: channels, chunk: samples_per_chunk }
            }
            EditAudio::RemoveFrame { frame, .. } => {
                let frame = *frame as usize;
                if frame >= frames {
                    return Err(fault("stdio.wav.frame-stale", format!("Frame {frame} no longer exists")));
                }
                PlanKind::RemoveSamples { index: frame * channels, count: channels, chunk: samples_per_chunk }
            }
            EditAudio::CutFrames { value, .. } => {
                let (start, end) = parse_frame_range(value)?;
                if start >= end || end > frames {
                    return Err(fault("stdio.wav.frame-range", format!("Frame range {start}-{end} must satisfy 0 <= start < end <= {frames}")));
                }
                PlanKind::RemoveSamples { index: start * channels, count: (end - start) * channels, chunk: samples_per_chunk }
            }
            EditAudio::AppendChannel { .. } | EditAudio::InsertChannel { .. } | EditAudio::RemoveChannel { .. } => {
                let (channel, insert) = match command {
                    EditAudio::AppendChannel { .. } => (channels, true),
                    EditAudio::InsertChannel { channel, .. } => (*channel as usize, true),
                    EditAudio::RemoveChannel { channel, .. } => (*channel as usize, false),
                    _ => unreachable!(),
                };
                if (insert && channel > channels) || (!insert && channel >= channels) {
                    return Err(fault("stdio.wav.channel-stale", format!("Channel {channel} is outside the current {channels}-channel layout")));
                }
                if !insert && channels == 1 {
                    return Err(fault("stdio.wav.last-channel", "A WAV document must retain at least one channel"));
                }
                let new_channels = if insert { channels + 1 } else { channels - 1 };
                let widest = channels.max(new_channels);
                if widest.checked_mul(bytes).is_none_or(|frame_bytes| frame_bytes > PATCH_PAYLOAD_BYTES) {
                    return Err(fault("stdio.wav.frame-too-wide", format!("One transformed frame needs more than the {PATCH_PAYLOAD_BYTES}-byte retained patch envelope")));
                }
                let frames_per_chunk = samples_per_chunk / widest;
                let chunks = frames.div_ceil(frames_per_chunk);
                let format = updated_format(new_channels, bytes, snapshot.fmt.sample_rate)?;
                PlanKind::RewriteChannels { channel, old_channels: channels, frame_count: frames, frames_per_chunk, chunks, insert, format }
            }
            EditAudio::SetSampleRate { value, .. } => {
                let sample_rate = value.parse::<u32>().ok().filter(|value| *value > 0).ok_or_else(|| fault("stdio.wav.sample-rate", "Sample rate must be a positive integer in Hz"))?;
                PlanKind::SetFormat(updated_format(channels, bytes, sample_rate)?)
            }
        };
        let items = match &kind {
            PlanKind::SetSample { .. } | PlanKind::SetFormat(_) => 1,
            PlanKind::InsertSamples { count, chunk, .. } | PlanKind::RemoveSamples { count, chunk, .. } => count.div_ceil(*chunk),
            PlanKind::RewriteChannels { chunks, .. } => chunks + 1,
        };
        CAPACITY.rows_for_items(items).ok_or_else(|| fault("stdio.wav.audio-edit-too-large", format!("Audio edit needs {items} retained mutations; maximum is {}", CAPACITY.invertible_items())))?;
        Ok(Self { kind, items })
    }

    fn requires_format(&self) -> bool {
        matches!(self.kind, PlanKind::RewriteChannels { .. } | PlanKind::SetFormat(_))
    }

    fn mutation(&self, ordinal: usize, snapshot: &WavSnapshot, format_ext: &mut Option<Option<Vec<u8>>>) -> Option<WavMutation> {
        match &self.kind {
            PlanKind::SetSample { index, value } if ordinal == 0 => Some(WavMutation::PatchData(patch_data::PatchData { index: *index as u64, remove_count: 1, data: value.data(), move_to: None })),
            PlanKind::InsertSamples { index, count, chunk } => {
                let offset = ordinal * chunk;
                (offset < *count).then(|| WavMutation::PatchData(patch_data::PatchData { index: (*index + offset) as u64, remove_count: 0, data: zeros(&snapshot.data, (*chunk).min(*count - offset)), move_to: None }))
            }
            PlanKind::RemoveSamples { index, count, chunk } => {
                let offset = ordinal * chunk;
                (offset < *count).then(|| WavMutation::PatchData(patch_data::PatchData { index: *index as u64, remove_count: (*chunk).min(*count - offset) as u64, data: empty(&snapshot.data), move_to: None }))
            }
            PlanKind::RewriteChannels { channel, old_channels, frame_count, frames_per_chunk, chunks, insert, format } => {
                if ordinal == *chunks {
                    return format_ext.take().map(|ext| WavMutation::SetFmt(set_fmt::SetFmt { fmt: build_fmt(&snapshot.fmt, *format, ext) }));
                }
                if ordinal > *chunks {
                    return None;
                }
                let reverse_chunk = chunks - 1 - ordinal;
                let start_frame = reverse_chunk * frames_per_chunk;
                let local_frames = (*frames_per_chunk).min(frame_count - start_frame);
                let data = rewrite_channels(&snapshot.data, start_frame, local_frames, *old_channels, *channel, *insert);
                Some(WavMutation::PatchData(patch_data::PatchData { index: (start_frame * old_channels) as u64, remove_count: (local_frames * old_channels) as u64, data, move_to: None }))
            }
            PlanKind::SetFormat(format) if ordinal == 0 => format_ext.take().map(|ext| WavMutation::SetFmt(set_fmt::SetFmt { fmt: build_fmt(&snapshot.fmt, *format, ext) })),
            _ => None,
        }
    }
}

/// ✂️ Parses a half-open frame range written `start-end`, both counted in whole frames.
pub(crate) fn parse_frame_range(value: &str) -> Result<(usize, usize), Fault> {
    let invalid = || fault("stdio.wav.frame-range", "Frame range must be written start-end with whole frame numbers. / Der Framebereich muss als Start-Ende mit ganzen Framenummern geschrieben werden.");
    let whole = |text: &str| Some(text.trim()).filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())).and_then(|text| text.parse::<usize>().ok());
    let (start, end) = value.trim().split_once('-').ok_or_else(invalid)?;
    Ok((whole(start).ok_or_else(invalid)?, whole(end).ok_or_else(invalid)?))
}

fn number_arg(id: &'static str, en: &'static str, de: &'static str, minimum: f64, maximum: f64) -> ActionArgDef {
    let mut argument = ActionArgDef::number(id, LocalizedLabel::native(en, de)).required();
    if let ArgSchema::Number { min, max, step, integer, .. } = &mut argument.schema {
        *min = Some(minimum);
        *max = Some(maximum);
        *step = Some(1.0);
        *integer = true;
    }
    argument
}

fn revision_arg() -> ActionArgDef {
    ActionArgDef::document_revision("revision", LocalizedLabel::native("Document revision", "Dokumentrevision"))
}

pub fn extra_actions() -> Vec<ActionDefinition> {
    [
        ActionDefinition::bounded_catalog(INSERT_FRAME_ACTION_ID, LocalizedLabel::native("Insert frame", "Frame einfügen"), ActionKind::Mutation)
            .describe(LocalizedLabel::native("Inserts one silent sample frame across all channels before the given frame number; needs the current document revision.", "Fügt vor der angegebenen Framenummer einen stillen Abtastframe in allen Kanälen ein; benötigt die aktuelle Dokumentrevision."))
            .with_args([number_arg("row", "Frame", "Frame", 0.0, u32::MAX as f64), revision_arg()])
            .in_palette(false),
        ActionDefinition::bounded_catalog(INSERT_CHANNEL_ACTION_ID, LocalizedLabel::native("Insert channel", "Kanal einfügen"), ActionKind::Mutation)
            .describe(LocalizedLabel::native("Inserts one silent channel before the given channel number; needs the current document revision.", "Fügt vor der angegebenen Kanalnummer einen stillen Kanal ein; benötigt die aktuelle Dokumentrevision."))
            .with_args([number_arg("column", "Channel", "Kanal", 0.0, u16::MAX as f64), revision_arg()])
            .in_palette(false),
    ]
    .map(|mut action| {
        action.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
        action
    })
    .into()
}

pub fn extra_commands() -> Vec<CommandDefinition> {
    [
        CommandDefinition::bounded_catalog(SET_SAMPLE_RATE_ACTION_ID, LocalizedLabel::native("Set sample rate", "Abtastrate setzen"), "document", ActionKind::Mutation).describe(LocalizedLabel::native("Sets the playback sample rate of the audio file in hertz without resampling the stored samples.", "Setzt die Abtastrate der Audiodatei in Hertz, ohne die gespeicherten Abtastwerte neu zu berechnen."))
            .with_args([revision_arg(), ActionArgDef::text("value", LocalizedLabel::native("Sample rate (Hz)", "Abtastrate (Hz)")).required()])
            .with_in_palette(false),
        CommandDefinition::bounded_catalog(CUT_FRAMES_ACTION_ID, LocalizedLabel::native("Cut frames", "Frames ausschneiden"), "document", ActionKind::Mutation).destructive().describe(LocalizedLabel::native("Trims the audio to the given sample frame range, written as start-end, and discards everything outside it.", "Kürzt die Audiodaten auf den angegebenen, als Start-Ende notierten Bereich von Abtastframes und verwirft alles außerhalb."))
            .with_args([revision_arg(), ActionArgDef::text("value", LocalizedLabel::native("Frame range (start-end)", "Framebereich (Start-Ende)")).required()])
            .with_in_palette(false),
    ]
    .map(|mut command| {
        command.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
        command
    })
    .into()
}

#[derive(Default)]
pub struct EditAudioWork {
    tool_id: Option<&'static str>,
    plan: Option<AudioPlan>,
    format_ext_copy: RetainedBytesCopy,
    format_ext: Option<Option<Vec<u8>>>,
    cursor: usize,
    mutations: Vec<WavMutation>,
    pending: Option<WavMutation>,
    ext_pending: Option<Vec<u8>>,
    retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    complete: bool,
    closing: bool,
}

impl EditAudioWork {
    pub fn new(tool_id: &'static str) -> Self {
        Self { tool_id: Some(tool_id), ..Self::default() }
    }
}

impl ArtifactCommandWork<EditorApp<WavEditor>> for EditAudioWork {
    fn terminal_frame_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
    fn tool_id(&self) -> &'static str {
        self.tool_id.unwrap_or(SET_SAMPLE_ACTION_ID)
    }

    fn extent(&self, command: &WavEditCommand, snapshot: &WavSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<WavEditor>>>) -> Option<usize> {
        let WavEditCommand::EditAudio(command) = command else { return None };
        let plan = AudioPlan::new(command, snapshot).ok()?;
        CAPACITY.rows_for_items(plan.items)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<WavEditor>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: PATCH_PAYLOAD_BYTES, depth: 1, ..Default::default() })
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<WavEditor>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<WavEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.closing || self.complete {
            return Err(fault("stdio.wav.audio-work-closed", "WAV audio edit work is already closed"));
        }
        let WavEditCommand::EditAudio(command) = input.command else {
            return Err(fault("stdio.wav.audio-route-mismatch", "WAV audio edit work received another command"));
        };
        if action_id(command) != self.tool_id() {
            return Err(fault("app.command.tool-mismatch", "WAV audio command does not match its retained tool"));
        }
        if self.plan.is_none() {
            let canonical = semio_s_artifact_stdio_contract::window_kit_canonical_revision(input.operation.canonical_base_revision);
            if revision(command) != canonical {
                return Err(fault("stdio.wav.audio-conflict", "The WAV document changed before this audio edit was applied"));
            }
            self.plan = Some(AudioPlan::new(command, input.snapshot)?);
            return Ok(ArtifactCommandWorkStep::Progress { stage: "wav-audio-prepare", preview: br#"{"en":"Preparing audio edit","de":"Audiobearbeitung wird vorbereitet"}"# });
        }
        let plan = self.plan.as_ref().expect("audio plan prepared");
        if plan.requires_format() && self.format_ext.is_none() {
            match input.snapshot.fmt.ext.as_deref() {
                None => self.format_ext = Some(None),
                Some(source) => {
                    self.format_ext_copy.advance(source, PATCH_PAYLOAD_BYTES).map_err(|message| fault("stdio.wav.format-copy", message))?;
                    if self.format_ext_copy.is_complete() {
                        self.format_ext = Some(self.format_ext_copy.take());
                    }
                }
            }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "wav-audio-format", preview: br#"{"en":"Preserving audio format metadata","de":"Audioformat-Metadaten werden erhalten"}"# });
        }
        if self.cursor < plan.items {
            if let Some(mutation) = plan.mutation(self.cursor, input.snapshot, &mut self.format_ext) {
                self.mutations.push(mutation);
            }
            self.cursor += 1;
            return Ok(ArtifactCommandWorkStep::Progress { stage: "wav-audio-edit", preview: br#"{"en":"Editing audio frames","de":"Audioframes werden bearbeitet"}"# });
        }
        self.complete = true;
        let mutations = std::mem::take(&mut self.mutations);
        Ok(ArtifactCommandWorkStep::Complete(Emit { artifact_mutations: mutations, ..Default::default() }))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::retained_clone::RetainedCloneProgress;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        if demand == semio_framework_value::RetirementDemand::default() { return Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress::default() }); }
        semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {
            use semio_framework_value::RetainedCloneStep;
            let grant = effect.grant();
            let item = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            let progress = if self.retirement.is_some() {
                match store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retirement, grant.maximum_copy_bytes, effect) {
                    semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result?.progress(),
                    semio_framework_value::RetainedWorkPoll::Pending { .. } => RetainedCloneProgress::default(),
                }
            } else if self.pending.is_some() {
                store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.pending, &mut self.retirement, effect).result?.progress()
            } else if let Some(mutation) = self.mutations.pop() {
                self.pending = Some(mutation);
                item
            } else if self.mutations.capacity() != 0 {
                let released_bytes = std::mem::take(&mut self.mutations).capacity() * size_of::<WavMutation>();
                RetainedCloneProgress { released_bytes, ..item }
            } else if !self.format_ext_copy.terminal_is_empty() {
                let child = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                match self.format_ext_copy.close_step(child) { InteractiveJobCloseStep::Pending { progress } | InteractiveJobCloseStep::Complete { progress } => progress, InteractiveJobCloseStep::Blocked => RetainedCloneProgress::default() }
            } else if self.format_ext.is_some() {
                self.ext_pending = self.format_ext.take().flatten();
                item
            } else if self.ext_pending.is_some() {
                store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.ext_pending, &mut self.retirement, effect).result?.progress()
            } else {
                self.plan = None;
                item
            };
            Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.close_demands(0)?.depth) }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.plan.is_none() && self.format_ext_copy.terminal_is_empty() && self.format_ext.is_none() && self.ext_pending.is_none() && self.pending.is_none() && self.retirement.is_none() && self.mutations.is_empty() && self.mutations.capacity() == 0
    }
}

impl EditAudioWork {
    fn close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::RetirementDemand;
        let item = RetirementDemand { depth: 1, ..Default::default() };
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        if self.pending.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.pending); }
        if !self.mutations.is_empty() { return Ok(item); }
        if self.mutations.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.mutations.capacity() * size_of::<WavMutation>(), depth: 1, ..Default::default() }); }
        if !self.format_ext_copy.terminal_is_empty() { return Ok(self.format_ext_copy.close_demands()); }
        if self.format_ext.is_some() { return Ok(item); }
        if self.ext_pending.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.ext_pending); }
        if self.plan.is_some() { return Ok(item); }
        Ok(Default::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{ColdMutation, Mutation, MutationDiff};

    fn apply_all(base: &WavSnapshot, mutations: &[WavMutation]) -> WavSnapshot {
        mutations.iter().fold(base.clone(), |snapshot, mutation| protocol::apply_diff_cold(<WavMutation as ColdMutation<WavSnapshot>>::diff(mutation, &snapshot).diff(), &snapshot).expect("planned mutation applies"))
    }

    #[test]
    fn channel_rewrite_is_chunked_reversible_and_format_coherent() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🎚️natural-edit/🔣️.json")).expect("neutral audio-edit fixture parses");
        let base: WavSnapshot = semio_framework_pack_json::from_json_str(&serde_json::to_string(&fixture["before"]).expect("fixture before prints"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture before decodes");
        let command = EditAudio::InsertChannel { channel: fixture["insertChannel"]["channel"].as_u64().expect("channel") as u32, revision: "rev".into() };
        let plan = AudioPlan::new(&command, &base).expect("channel insertion plans");
        let mut format_ext = Some(base.fmt.ext.clone());
        let mutations = (0..plan.items).filter_map(|ordinal| plan.mutation(ordinal, &base, &mut format_ext)).collect::<Vec<_>>();
        let mut edited = base.clone();
        let mut inverses = Vec::new();
        for mutation in &mutations {
            inverses.push(<WavMutation as ColdMutation<WavSnapshot>>::inverse(mutation, &edited).expect("valid retained mutation inverse fixture"));
            edited = apply_all(&edited, std::slice::from_ref(mutation));
        }
        let expected_data = fixture["insertChannel"]["expectedData"].as_array().expect("expected data").iter().map(|value| value.as_i64().expect("sample") as i16).collect::<Vec<_>>();
        assert_eq!(edited.data, WavData::Pcm16(expected_data.clone()));
        assert_eq!(
            (edited.fmt.channels, edited.fmt.block_align, edited.fmt.byte_rate),
            (
                fixture["insertChannel"]["expectedChannels"].as_u64().expect("channels") as u16,
                fixture["insertChannel"]["expectedBlockAlign"].as_u64().expect("block align") as u16,
                fixture["insertChannel"]["expectedByteRate"].as_u64().expect("byte rate") as u32,
            ),
        );
        let native = crate::standards::riff_pcm::subsets::any::io::try_encode_wav(&edited).expect("edited WAV encodes");
        let mut cursor = std::io::Cursor::new(&native);
        let riff = riff::Chunk::read(&mut cursor, 0).expect("independent RIFF oracle reads edited WAVE");
        let chunks = riff.iter(&mut cursor).collect::<Result<Vec<_>, _>>().expect("independent RIFF oracle walks edited chunks");
        let fmt = chunks.iter().find(|chunk| chunk.id().as_str() == "fmt ").expect("fmt chunk").read_contents(&mut cursor).expect("fmt payload");
        let data = chunks.iter().find(|chunk| chunk.id().as_str() == "data").expect("data chunk").read_contents(&mut cursor).expect("data payload");
        assert_eq!(u16::from_le_bytes([fmt[2], fmt[3]]), edited.fmt.channels);
        assert_eq!(u32::from_le_bytes([fmt[8], fmt[9], fmt[10], fmt[11]]), edited.fmt.byte_rate);
        assert_eq!(u16::from_le_bytes([fmt[12], fmt[13]]), edited.fmt.block_align);
        assert_eq!(&fmt[18..], &[170, 187, 204]);
        assert_eq!(data, expected_data.into_iter().flat_map(i16::to_le_bytes).collect::<Vec<_>>());
        assert_eq!(crate::standards::riff_pcm::subsets::any::io::decode_wav(&native).expect("edited WAV reopens"), edited);
        let mut restored = edited;
        for batch in inverses.into_iter().rev() {
            for inverse in batch {
                restored = apply_all(&restored, &[inverse]);
            }
        }
        assert_eq!(restored, base);
        let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("command schema parses");
        assert_eq!(schema["$id"], PAYLOAD_SCHEMA);
    }

    #[test]
    fn retained_channel_edit_reports_localized_progress_refuses_stale_and_retires_incrementally() {
        use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};

        let mut fmt = WavFmt::default();
        fmt.channels = 2;
        fmt.block_align = 4;
        fmt.byte_rate = fmt.sample_rate * u32::from(fmt.block_align);
        let snapshot = WavSnapshot { fmt, data: WavData::Pcm16(vec![7; 40_000]), ..WavSnapshot::default() };
        let config = semio_plugin::NoConfig::default();
        let history = semio_plugin::HistoryView::empty();
        let interaction = protocol::InteractionState::default();
        let hover = semio_plugin::app::InteractionHoverState::default();
        let operation =
            semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "wav-audio-retained".into(), operation_id: 2, generation: 3, canonical_base_revision: [4; 32], authoring_seed: "authoring-seed-test".into(), retained: semio_s_artifact_stdio_contract::testing::unbounded_grant() };
        let revision = semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision);
        let command = WavEditCommand::EditAudio(EditAudio::InsertChannel { channel: 1, revision });
        let input = ArtifactCommandInputs { snapshot_owner: None, command: &command, snapshot: &snapshot, config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
        let mut work = EditAudioWork::new(INSERT_CHANNEL_ACTION_ID);
        assert!(work.extent(&command, &snapshot, &interaction, None).is_some_and(|extent| extent > 2));
        for expected_stage in ["wav-audio-prepare", "wav-audio-format", "wav-audio-edit"] {
            let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); let ArtifactCommandWorkStep::Progress { stage, preview } = work
                .step(
                    &input,
                    &mut semio_framework_job::StepContext::new(
                        semio_framework_job::allocate_operation_id(),
                        semio_framework_job::Generation(1),
                        semio_framework_job::StepBudget::new(256, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()),
                        semio_framework_job::root_cancel_token(),
                        || Some(0),
                        &mut 0,
                    &mut step_progress),
                )
                .expect("retained audio step")
            else {
                panic!("audio edit must report progress")
            };
            assert_eq!(stage, expected_stage);
            let preview = std::str::from_utf8(preview).expect("localized progress");
            assert!(preview.contains("en") && preview.contains("de"));
        }
        work.begin_close();
        assert!(matches!(semio_framework_job::close_with_self_funded_context(semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }, |cx| work.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Pending { progress } if progress == Default::default()));
        assert!(!work.terminal_is_empty());
        while !work.terminal_is_empty() {
            assert!(!matches!(semio_framework_job::close_with_self_funded_context(semio_s_artifact_stdio_contract::editing::ample_close_grant(), |cx| work.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Blocked));
        }
        assert_eq!(snapshot.data, WavData::Pcm16(vec![7; 40_000]));

        let stale = WavEditCommand::EditAudio(EditAudio::InsertChannel { channel: 1, revision: "stale".into() });
        let stale_input = ArtifactCommandInputs { snapshot_owner: None, command: &stale, snapshot: &snapshot, config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
        let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); assert!(EditAudioWork::new(INSERT_CHANNEL_ACTION_ID)
            .step(
                &stale_input,
                &mut semio_framework_job::StepContext::new(
                    semio_framework_job::allocate_operation_id(),
                    semio_framework_job::Generation(1),
                    semio_framework_job::StepBudget::new(256, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()),
                    semio_framework_job::root_cancel_token(),
                    || Some(0),
                    &mut 0,
                &mut step_progress),
            )
            .is_err());
    }

    #[test]
    fn addressed_actions_require_exact_frame_channel_and_revision_arguments() {
        let revision = "0123456789abcdef";
        let insert_frame = semio_framework_value::DslValue::Object(vec![("row".into(), semio_framework_value::DslValue::uint(7)), ("revision".into(), semio_framework_value::DslValue::String(revision.into()))]);
        assert_eq!(from_action(INSERT_FRAME_ACTION_ID, Some(&insert_frame)).expect("addressed frame action"), EditAudio::InsertFrame { frame: 7, revision: revision.into() });
        let remove_channel = semio_framework_value::DslValue::Object(vec![("column".into(), semio_framework_value::DslValue::uint(3)), ("revision".into(), semio_framework_value::DslValue::String(revision.into()))]);
        assert_eq!(from_action(semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID, Some(&remove_channel)).expect("addressed channel action"), EditAudio::RemoveChannel { channel: 3, revision: revision.into() });
        let sample = semio_framework_value::DslValue::Object(vec![
            ("row".into(), semio_framework_value::DslValue::uint(11)),
            ("column".into(), semio_framework_value::DslValue::uint(5)),
            ("revision".into(), semio_framework_value::DslValue::String(revision.into())),
            ("value".into(), semio_framework_value::DslValue::String("-8".into())),
        ]);
        assert_eq!(from_action(SET_SAMPLE_ACTION_ID, Some(&sample)).expect("addressed sample action"), EditAudio::SetSample { frame: 11, channel: 5, revision: revision.into(), value: "-8".into() });
        assert!(extra_actions().iter().all(|action| !action.in_palette));
    }

    #[test]
    fn channel_rewrite_refuses_a_frame_wider_than_one_retained_patch() {
        let channels = PATCH_PAYLOAD_BYTES / std::mem::size_of::<i16>();
        assert!(channels < usize::from(u16::MAX));
        let block_align = u16::try_from(channels * std::mem::size_of::<i16>()).expect("bounded block alignment");
        let snapshot = WavSnapshot { fmt: WavFmt { channels: channels as u16, sample_rate: 1, byte_rate: u32::from(block_align), block_align, ..WavFmt::default() }, data: WavData::Pcm16(vec![1; channels]), ..WavSnapshot::default() };
        let error = AudioPlan::new(&EditAudio::AppendChannel { revision: "r".into() }, &snapshot).expect_err("the inserted channel makes one frame wider than a retained patch");
        assert_eq!(error.code.0, "stdio.wav.frame-too-wide");
    }

    #[test]
    fn wide_frame_removal_pages_at_one_stable_index_and_is_exactly_reversible() {
        let channels = PATCH_PAYLOAD_BYTES / std::mem::size_of::<i16>() + 1;
        let block_align = u16::try_from(channels * std::mem::size_of::<i16>()).expect("bounded block alignment");
        let mut values = vec![1; channels];
        values.extend(vec![2; channels]);
        let base = WavSnapshot { fmt: WavFmt { channels: channels as u16, sample_rate: 1, byte_rate: u32::from(block_align), block_align, ..WavFmt::default() }, data: WavData::Pcm16(values), ..WavSnapshot::default() };
        let plan = AudioPlan::new(&EditAudio::RemoveFrame { frame: 0, revision: "r".into() }, &base).expect("wide frame removal plans");
        assert_eq!(plan.items, 2);
        let mut format_ext = None;
        let mutations = (0..plan.items).filter_map(|ordinal| plan.mutation(ordinal, &base, &mut format_ext)).collect::<Vec<_>>();
        assert!(mutations.iter().all(|mutation| matches!(mutation, WavMutation::PatchData(patch_data::PatchData { index: 0, .. }))));
        let mut edited = base.clone();
        let mut inverses = Vec::new();
        for mutation in &mutations {
            inverses.push(<WavMutation as ColdMutation<WavSnapshot>>::inverse(mutation, &edited).expect("valid retained mutation inverse fixture"));
            edited = apply_all(&edited, std::slice::from_ref(mutation));
        }
        assert_eq!(edited.data, WavData::Pcm16(vec![2; channels]));
        for batch in inverses.into_iter().rev() {
            for inverse in batch {
                edited = apply_all(&edited, &[inverse]);
            }
        }
        assert_eq!(edited, base);
    }

    #[test]
    fn cutting_a_frame_range_is_one_exactly_reversible_edit_and_refuses_invalid_ranges() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🎚️natural-edit/🔣️.json")).expect("neutral audio-edit fixture parses");
        let base: WavSnapshot = semio_framework_pack_json::from_json_str(&serde_json::to_string(&fixture["before"]).expect("fixture before prints"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture before decodes");
        let plan = AudioPlan::new(&EditAudio::CutFrames { revision: "r".into(), value: fixture["cutFrames"]["range"].as_str().expect("range").into() }, &base).expect("frame range cut plans");
        let mut format_ext = None;
        let mutations = (0..plan.items).filter_map(|ordinal| plan.mutation(ordinal, &base, &mut format_ext)).collect::<Vec<_>>();
        let mut edited = base.clone();
        let mut inverses = Vec::new();
        for mutation in &mutations {
            inverses.push(<WavMutation as ColdMutation<WavSnapshot>>::inverse(mutation, &edited).expect("valid retained mutation inverse fixture"));
            edited = apply_all(&edited, std::slice::from_ref(mutation));
        }
        let expected = fixture["cutFrames"]["expectedData"].as_array().expect("expected data").iter().map(|value| value.as_i64().expect("sample") as i16).collect::<Vec<_>>();
        assert_eq!(edited.data, WavData::Pcm16(expected));
        for batch in inverses.into_iter().rev() {
            for inverse in batch {
                edited = apply_all(&edited, &[inverse]);
            }
        }
        assert_eq!(edited, base);
        for refused in fixture["cutFrames"]["refused"].as_array().expect("refused ranges") {
            let error = AudioPlan::new(&EditAudio::CutFrames { revision: "r".into(), value: refused.as_str().expect("range").into() }, &base).expect_err("invalid range is refused");
            assert_eq!(error.code.0, "stdio.wav.frame-range");
        }
    }

    #[test]
    fn large_format_extension_is_copied_in_pages_and_cancelled_with_exact_grants() {
        use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};

        assert!(PATCH_PAYLOAD_BYTES + 17 <= u16::MAX as usize);
        let extension = (0..PATCH_PAYLOAD_BYTES + 17).map(|index| (index % 251) as u8).collect::<Vec<_>>();
        let snapshot = WavSnapshot { fmt: WavFmt { ext: Some(extension.clone()), ..WavFmt::default() }, data: WavData::Pcm16(vec![1, 2]), ..WavSnapshot::default() };
        let config = semio_plugin::NoConfig::default();
        let history = semio_plugin::HistoryView::empty();
        let interaction = protocol::InteractionState::default();
        let hover = semio_plugin::app::InteractionHoverState::default();
        let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "wav-format-copy".into(), operation_id: 2, generation: 3, canonical_base_revision: [6; 32], authoring_seed: "authoring-seed-test".into(), retained: semio_s_artifact_stdio_contract::editing::ample_close_grant() };
        let revision = semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision);
        let command = WavEditCommand::EditAudio(EditAudio::SetSampleRate { revision, value: "22050".into() });
        let input = ArtifactCommandInputs { snapshot_owner: None, command: &command, snapshot: &snapshot, config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };

        let mut completed = EditAudioWork::new(SET_SAMPLE_RATE_ACTION_ID);
        let mut format_steps = 0;
        let emitted = loop {
            let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); match completed
                .step(
                    &input,
                    &mut semio_framework_job::StepContext::new(
                        semio_framework_job::allocate_operation_id(),
                        semio_framework_job::Generation(1),
                        semio_framework_job::StepBudget::new(256, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()),
                        semio_framework_job::root_cancel_token(),
                        || Some(0),
                        &mut 0,
                    &mut step_progress),
                )
                .expect("format edit advances")
            {
                ArtifactCommandWorkStep::Progress { stage: "wav-audio-format", .. } => format_steps += 1,
                ArtifactCommandWorkStep::Progress { .. } => {}
                ArtifactCommandWorkStep::Complete(emit) => break emit,
                ArtifactCommandWorkStep::Pending { .. } | ArtifactCommandWorkStep::CompleteGenesis | ArtifactCommandWorkStep::Replay { .. } | ArtifactCommandWorkStep::CompleteWithEphemeral { .. } | ArtifactCommandWorkStep::CompleteDownload { .. } => panic!("unexpected format edit step"),
            }
        };
        assert!(format_steps >= 3, "reserve plus two byte pages are observable progress");
        let [WavMutation::SetFmt(set_fmt::SetFmt { fmt })] = emitted.artifact_mutations.as_slice() else { panic!("sample-rate edit emits one format mutation") };
        assert_eq!(fmt.ext.as_deref(), Some(extension.as_slice()));
        assert_eq!(fmt.sample_rate, 22_050);

        let mut cancelled = EditAudioWork::new(SET_SAMPLE_RATE_ACTION_ID);
        for _ in 0..3 {
            let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); assert!(matches!(
                cancelled
                    .step(
                        &input,
                        &mut semio_framework_job::StepContext::new(
                            semio_framework_job::allocate_operation_id(),
                            semio_framework_job::Generation(1),
                            semio_framework_job::StepBudget::new(256, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()),
                            semio_framework_job::root_cancel_token(),
                            || Some(0),
                            &mut 0
                        , &mut step_progress)
                    )
                    .expect("partial format copy advances"),
                ArtifactCommandWorkStep::Progress { .. }
            ));
        }
        cancelled.begin_close();
        assert!(matches!(semio_framework_job::close_with_self_funded_context(semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }, |cx| cancelled.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Pending { progress } if progress == Default::default()));
        while !cancelled.terminal_is_empty() {
            let step = semio_framework_job::close_with_self_funded_context(semio_s_artifact_stdio_contract::editing::ample_close_grant(), |cx| cancelled.close_step(cx)).expect("original fixture close turn");
            if let InteractiveJobCloseStep::Pending { progress } = step {
                assert!(progress.copied_items <= 1);
            }
        }
        assert_eq!(snapshot.fmt.ext.as_deref(), Some(extension.as_slice()));
    }

    #[test]
    fn natural_audio_command_binary_round_trip_preserves_revision_and_selection() {
        let command = WavEditCommand::EditAudio(EditAudio::SetSample { frame: 3, channel: 1, revision: "0123456789abcdef".into(), value: "-27".into() });
        let bytes = <WavEditCommand as protocol::OpBinary>::encode_op(&command).expect("natural command encodes");
        assert_eq!(<WavEditCommand as protocol::OpBinary>::decode_op(&bytes).expect("natural command decodes"), command);
    }
}

