//! ⚙️ The host-bound job under both commands, free of the app: one bounded action per step, one blob request in flight.
use std::collections::{BTreeMap, VecDeque};

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pixels_tiles::{blob_links, image_link, EncodeJob, TileHash, TileLink};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::host::blob_port::{BlobOrder, BlobTransfer};
use semio_plugin::host::Host;
use semio_plugin::{MediaClass, MediaForm, MediaType};

/// 🖼️ One image of the document as contiguous RGBA8.
pub struct TileImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileDirection {
    Store,
    Load,
}

/// 🚦️ What one step did; `Done` counts the blobs that went to or came from the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileStep {
    Waiting,
    Advanced,
    Done(usize),
}

pub struct ImageTileJob {
    direction: TileDirection,
    images: VecDeque<TileImage>,
    encoding: Option<(TileImage, EncodeJob)>,
    blobs: BTreeMap<TileHash, Vec<u8>>,
    writes: VecDeque<TileHash>,
    walk: Vec<TileLink>,
    transfer: BlobTransfer,
    asked: Option<TileLink>,
    outgoing: Option<Vec<u8>>,
    address: Option<String>,
    checked: bool,
    count: usize,
}

fn refused(message: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvalidValue, message).into()
}

fn hex(hash: &TileHash) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl ImageTileJob {
    pub fn new(direction: TileDirection, images: Vec<TileImage>) -> Self {
        Self { direction, images: images.into(), encoding: None, blobs: BTreeMap::new(), writes: VecDeque::new(), walk: Vec::new(), transfer: BlobTransfer::default(), asked: None, outgoing: None, address: None, checked: false, count: 0 }
    }

    /// 👣️ One bounded action: advance the request in flight, issue the next one, or encode one more tile.
    pub fn step(&mut self, host: &Host, cx: &mut StepContext<'_>) -> Result<TileStep, OriginalTurnFailure> {
        if !self.transfer.is_idle() {
            return self.advance_transfer(host, cx);
        }
        self.checked = false;
        match self.direction {
            TileDirection::Store => {
                if let Some(hash) = self.writes.front().copied() {
                    if self.outgoing.is_none() {
                        self.outgoing = self.blobs.remove(&hash);
                    }
                    let media_type = MediaType { class: MediaClass::Data, form: MediaForm::Value };
                    if self.transfer.send(host, BlobOrder::Write { media_type, bytes: &mut self.outgoing }, cx)? {
                        self.writes.pop_front();
                        self.address = Some(hex(&hash));
                    }
                    return Ok(TileStep::Advanced);
                }
            }
            TileDirection::Load => {
                if let Some(link) = self.walk.last().copied() {
                    let mut address = Some(hex(&link.hash));
                    if self.transfer.send(host, BlobOrder::Load { hash: &mut address }, cx)? {
                        self.asked = self.walk.pop();
                    }
                    return Ok(TileStep::Advanced);
                }
            }
        }
        if let Some((image, job)) = self.encoding.as_mut() {
            job.step(&image.rgba, &mut self.blobs, 1).map_err(|_| refused("raster.tiles.invalid-image"))?;
            if let Some(reference) = job.result() {
                match self.direction {
                    TileDirection::Store => self.writes = self.blobs.keys().copied().collect(),
                    TileDirection::Load => self.walk.push(image_link(&reference)),
                }
                self.encoding = None;
            }
        } else if let Some(image) = self.images.pop_front() {
            let job = EncodeJob::new(image.width, image.height).map_err(|_| refused("raster.tiles.invalid-image"))?;
            self.encoding = Some((image, job));
        } else {
            return Ok(TileStep::Done(self.count));
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(TileStep::Advanced)
    }

    fn advance_transfer(&mut self, host: &Host, cx: &mut StepContext<'_>) -> Result<TileStep, OriginalTurnFailure> {
        if self.checked {
            self.transfer.close(host, cx)?;
            return Ok(TileStep::Advanced);
        }
        if !self.transfer.settle(cx)? {
            return Ok(if self.transfer.waiting() { TileStep::Waiting } else { TileStep::Advanced });
        }
        let Some(Ok(reply)) = self.transfer.reply() else { return Err(refused("raster.tiles.missing")) };
        match self.direction {
            TileDirection::Store => {
                if self.address.as_ref().map(String::as_bytes) != Some(reply) {
                    return Err(refused("raster.tiles.address-mismatch"));
                }
            }
            TileDirection::Load => {
                let link = self.asked.take().ok_or_else(|| refused("raster.tiles.missing"))?;
                if self.blobs.get(&link.hash).map(Vec::as_slice) != Some(reply) {
                    return Err(refused("raster.tiles.content-mismatch"));
                }
                self.walk.extend(blob_links(&link, reply).map_err(|_| refused("raster.tiles.malformed"))?);
            }
        }
        self.count += 1;
        self.checked = true;
        Ok(TileStep::Advanced)
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.transfer.close_demand(body)
    }

    /// 🛑️ One funded action toward a droppable job; `true` once no request is held. Cancel and normal end share it.
    pub fn close(&mut self, host: &Host, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.transfer.is_idle() {
            return self.transfer.close(host, cx);
        }
        Ok(true)
    }
}
