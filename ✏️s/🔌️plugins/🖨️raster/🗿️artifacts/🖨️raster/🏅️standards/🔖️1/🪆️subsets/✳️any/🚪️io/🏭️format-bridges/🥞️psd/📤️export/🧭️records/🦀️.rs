//! 🧭️ Ordered physical layer records for resumable Photoshop export.
use super::{group_export_layer, pixel_layer_projection, raster_psd_composite_preflight, PsdBlend, PsdCompression, PsdLayer, PsdVersion, RasterLayerNode, RasterPsdExportError, RasterSnapshot, SemioColorspace};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_psd::{psd_raw_layer_channel_extent, psd_raw_layer_record_into_named, PsdRawLayerChannelExtent, PsdRawLayerSection, PsdRawRgbFrames};

const MAXIMUM_NODES: usize = 128;
const MAXIMUM_PIXELS: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy)]
enum PhysicalKind { Pixel, Divider, Folder }

/// 🗂️ One Photoshop record and its subsequent channel lengths.
pub struct RasterPsdRawRecord {
    ordinal: usize,
    snapshot: usize,
    path: [u8; 33],
    path_len: usize,
    kind: PhysicalKind,
    channels: [PsdRawLayerChannelExtent; 5],
    channel_count: usize,
}

impl RasterPsdRawRecord {
    /// 🛤️ Snapshot address of a pixel record, with folder metadata represented separately.
    pub fn layer_path(&self) -> Option<&[u8]> {
        matches!(self.kind, PhysicalKind::Pixel).then_some(&self.path[..self.path_len])
    }

    /// 🎚️ Channel order and exact encoded lengths, including compression words.
    pub fn channels(&self) -> &[PsdRawLayerChannelExtent] { &self.channels[..self.channel_count] }
}

/// 📄️ A bounded turn of physical layer output, carrying the original copy receipt.
pub struct RasterPsdChannelTurn {
    pub written: usize,
    pub done: bool,
    pub progress: RetainedCloneProgress,
}

/// 🧵️ Streams physical layer channels in Photoshop order, including their Raw compression words.
#[derive(Default)]
pub struct RasterPsdRawChannelCursor {
    record: usize,
    channel: usize,
    offset: usize,
}

impl RasterPsdRawChannelCursor {
    /// 🎚️ Copies one chunk into a supplied output page using a retained work-effect grant.
    pub fn advance(&mut self, snapshot: &RasterSnapshot, record: &RasterPsdRawRecord, out: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RasterPsdChannelTurn>> {
        let start = effect.performed_work();
        let result = (|| {
            let invalid = |reason| ValueError::literal(ValueRefusalKind::InvalidValue, reason);
            if snapshot as *const RasterSnapshot as usize != record.snapshot {
                return Err(invalid("raster.psd.source-changed"));
            }
            if self.record != 0 && self.record != record.ordinal {
                return Err(invalid("raster.psd.layer-record-changed"));
            }
            let Some(channel) = record.channels().get(self.channel) else {
                return Ok(Some(RasterPsdChannelTurn { written: 0, done: true, progress: RetainedCloneProgress::default() }));
            };
            let grant = effect.grant();
            let lookup = super::PsdRawPlaneWork::lookup_work();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || out.is_empty() || effect.remaining_work_units()? <= lookup {
                return Ok(None);
            }
            let left = channel.channel_bytes as usize - self.offset;
            let bound = ((effect.remaining_work_units()? - lookup) / 4) as usize;
            let count = out.len().min(left).min(grant.maximum_copy_bytes).min(4096).min(bound);
            if count == 0 { return Ok(None); }
            if !effect.performed(lookup + (count as u64) * 4)? {
                return Err(invalid("raster.psd.work-limit"));
            }
            let prefix = count.min(2_usize.saturating_sub(self.offset));
            if count > prefix {
                let path = record.layer_path().ok_or_else(|| invalid("raster.psd.layer-channel"))?;
                super::raw_plane_work::write_layer_samples(snapshot, path, channel.channel_id, self.offset + prefix - 2, &mut out[prefix..count])?;
            }
            out[..prefix].fill(0);
            self.record = record.ordinal;
            self.offset += count;
            if self.offset == channel.channel_bytes as usize {
                self.channel += 1;
                self.offset = 0;
            }
            Ok(Some(RasterPsdChannelTurn { written: count, done: self.channel == record.channel_count,
                progress: RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() } }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

/// 🧮️ Quotes and visits one physical Photoshop record at a time without materializing samples.
pub struct RasterPsdRawRecordCursor {
    snapshot: usize,
    path: [u8; 33],
    depth: usize,
    nodes: usize,
    pixels: usize,
    count: usize,
    record_bytes: u64,
    channel_bytes: u64,
    done: bool,
}

impl RasterPsdRawRecordCursor {
    /// 🧾️ Starts from the immutable snapshot with dimensions and merged bytes validated.
    pub fn new(snapshot: &RasterSnapshot) -> Result<Self, RasterPsdExportError> {
        raster_psd_composite_preflight(snapshot, PsdCompression::Raw)?;
        let pixels = snapshot.canvas.width as usize * snapshot.canvas.height as usize;
        Ok(Self { snapshot: snapshot as *const RasterSnapshot as usize, path: [0; 33], depth: 0, nodes: 0, pixels, count: 0, record_bytes: 0, channel_bytes: 0, done: false })
    }

    pub(super) fn validate_source(&self, snapshot: &RasterSnapshot) -> Result<(), RasterPsdExportError> {
        if self.snapshot != snapshot as *const RasterSnapshot as usize {
            return Err(RasterPsdExportError::Invalid("source revision changed"));
        }
        Ok(())
    }

    fn level<'a>(&self, snapshot: &'a RasterSnapshot, depth: usize) -> &'a [RasterLayerNode] {
        let mut nodes = snapshot.layers.as_slice();
        for index in &self.path[..depth] {
            let RasterLayerNode::Group { children, .. } = &nodes[usize::from(*index)] else { unreachable!() };
            nodes = children;
        }
        nodes
    }

    /// 🪜️ Emits one bounded record into an already-funded buffer.
    pub fn next_record(&mut self, snapshot: &RasterSnapshot, output: &mut Vec<u8>, maximum_record_bytes: usize) -> Result<Option<RasterPsdRawRecord>, RasterPsdExportError> {
        self.validate_source(snapshot)?;
        let mut level = self.depth;
        let mut nodes = self.level(snapshot, level);
        let kind = match nodes.get(usize::from(self.path[level])) {
            Some(RasterLayerNode::Group { .. }) => PhysicalKind::Divider,
            Some(_) => PhysicalKind::Pixel,
            None if level == 0 => { self.done = true; return Ok(None); }
            None => {
                level -= 1;
                nodes = self.level(snapshot, level);
                PhysicalKind::Folder
            }
        };
        let node = &nodes[usize::from(self.path[level])];
        let counts_node = !matches!(kind, PhysicalKind::Folder);
        if counts_node && self.nodes == MAXIMUM_NODES { return Err(RasterPsdExportError::Invalid("layer count")); }
        let (layer, section, samples, masked) = match kind {
            PhysicalKind::Pixel => {
                let source = pixel_layer_projection(snapshot, node, false)?;
                if source.image.colorspace != SemioColorspace::Rgba
                    || source.image_key.len() > 256 || source.mask_source.is_some_and(|(image, key, _)| image.colorspace != SemioColorspace::Rgba || key.len() > 256) {
                    return Err(RasterPsdExportError::Unsupported("pixel or mask source"));
                }
                (source.layer, None, source.pixels, source.mask_source.is_some())
            }
            PhysicalKind::Divider => {
                group_export_layer(node, level, false)?;
                (PsdLayer::default(), Some(PsdRawLayerSection::Divider), 0, false)
            }
            PhysicalKind::Folder => (group_export_layer(node, level, false)?, Some(PsdRawLayerSection::Folder { open: true, blend: PsdBlend::Normal }), 0, false),
        };
        let pixels = samples.checked_mul(if masked { 2 } else { 1 }).and_then(|n| self.pixels.checked_add(n))
            .filter(|&n| n <= MAXIMUM_PIXELS).ok_or(RasterPsdExportError::Invalid("pixel budget"))?;
        let ids = if section.is_some() { [-1, 0, 1, 2, -2] } else { [0, 1, 2, -1, -2] };
        let channel_count = if masked { 5 } else { 4 };
        let first = psd_raw_layer_channel_extent(&layer, ids[0], samples, 8, PsdVersion::Psd)
            .map_err(|_| RasterPsdExportError::Invalid("layer channel extent"))?;
        let mut channels = [first; 5];
        for (channel, id) in channels[1..channel_count].iter_mut().zip(&ids[1..channel_count]) {
            *channel = psd_raw_layer_channel_extent(&layer, *id, samples, 8, PsdVersion::Psd)
                .map_err(|_| RasterPsdExportError::Invalid("layer channel extent"))?;
        }
        let name = match (kind, node) {
            (PhysicalKind::Divider, _) => "</Layer group>",
            (_, RasterLayerNode::Pixel { name, .. } | RasterLayerNode::Group { name, .. }) => name.as_str(),
            _ => return Err(RasterPsdExportError::Unsupported("adjustment layer")),
        };
        let bytes = psd_raw_layer_record_into_named(&layer, name, PsdVersion::Psd, 8, section, &channels[..channel_count], output, maximum_record_bytes)
            .map_err(|_| RasterPsdExportError::Invalid("layer record extent"))?;
        let record = RasterPsdRawRecord { ordinal: self.count + 1, snapshot: self.snapshot, path: self.path, path_len: level + 1, kind, channels, channel_count };
        self.nodes += usize::from(counts_node);
        self.pixels = pixels;
        self.count += 1;
        self.record_bytes += bytes as u64;
        self.channel_bytes += record.channels().iter().map(|channel| channel.channel_bytes).sum::<u64>();
        self.depth = level;
        if matches!(kind, PhysicalKind::Divider) {
            self.depth += 1;
            self.path[self.depth] = 0;
        } else {
            self.path[level] += 1;
        }
        Ok(Some(record))
    }

    /// 🧱️ Returns the full framing after every physical record and channel has been quoted.
    pub fn frames(&self, snapshot: &RasterSnapshot) -> Result<Option<PsdRawRgbFrames>, RasterPsdExportError> {
        self.validate_source(snapshot)?;
        if !self.done { return Ok(None); }
        let canvas = &snapshot.canvas;
        PsdRawRgbFrames::new(PsdVersion::Psd, canvas.width, canvas.height, true, self.count, self.record_bytes, self.channel_bytes)
            .map(Some).map_err(|_| RasterPsdExportError::Invalid("document framing"))
    }
}
