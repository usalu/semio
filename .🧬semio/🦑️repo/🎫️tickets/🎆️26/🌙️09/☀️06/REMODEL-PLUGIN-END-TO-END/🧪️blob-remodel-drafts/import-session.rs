// DRAFT, never compiled. New file ✏️editor/📥️import-session: the pure core of the import run.
// `file_frames` moves here from the import command and answers `(prepared bytes, Prepared)` pairs; `photo_calibration` and
// `differs_from` move unchanged; `frame_mutations` is the body of `append_frames` for one picture, binding `asset` directly.

/// 🧺️ One prepared picture waiting for its blob.
pub struct Prepared {
    pub name: String,
    pub media_type: String,
    pub width: u32,
    pub height: u32,
    pub camera: Option<PhotoCamera>,
}

/// 📥️ One import: files in, one provisional change per stored picture out in picked order, a notice per refused file.
/// Dropping it cancels; nothing it wrote is referenced.
#[derive(Default)]
pub struct ImportSession {
    blobs: BlobImport,
    prepared: Vec<Prepared>,
    received: u32,
    total: u32,
    stream_id: Option<String>,
    camera_id: Option<String>,
    frames: u32,
    cutting: bool,
}

impl ImportSession {
    /// ➕️ Decodes one picked file and queues its picture. A refused file answers its notice, counts as received and adds
    /// nothing, so the other files go on.
    pub fn take(&mut self, input: ToolRunInput, scene: &RemodelingSnapshot, view: Option<&ViewModel>) -> Vec<Effect> {
        if input.index == 0 {
            self.received = 0;
        }
        self.total = input.total;
        self.received += 1;
        let (pictures, effects) = file_frames(&input, scene, view);
        for (bytes, prepared) in pictures {
            self.blobs.offer(bytes);
            self.prepared.push(prepared);
        }
        effects
    }

    /// 👣️ Writes at most `budget` bytes and answers the mutations of the pictures stored since the last step.
    pub fn step(&mut self, scene: &RemodelingSnapshot, mailbox: &BlobMailbox, waiter: Option<&BlobWaiter>, budget: usize, mint: &mut dyn FnMut(&str) -> String) -> (Vec<RemodelingMutation>, BlobImportState) {
        let step = self.blobs.step(mailbox, waiter, budget);
        self.cutting = step.bytes.completed < step.bytes.total && mailbox.backlog() < BLOB_IMPORT_BACKLOG;
        let mut mutations = Vec::new();
        for (place, file) in step.stored {
            let prepared = &self.prepared[place];
            let first = self.stream_id.is_none();
            let stream_id = self.stream_id.get_or_insert_with(|| mint("stream")).clone();
            let camera = prepared.camera.as_ref().filter(|_| first).map(|camera| photo_calibration(mint("camera"), camera));
            if first {
                self.camera_id = camera.as_ref().map(|camera| camera.id.clone());
            }
            let asset = ImageAsset { blob: BlobReference::new(&file, &prepared.media_type), width: prepared.width, height: prepared.height };
            mutations.extend(frame_mutations(scene, &stream_id, &prepared.name, self.frames, asset, camera));
            self.frames += 1;
        }
        (mutations, step.state)
    }

    /// 🔁️ Whether more bytes can be cut without waiting for the host.
    pub fn can_cut(&self) -> bool {
        self.cutting
    }

    /// 🏁️ Whether every picked file arrived and every picture is stored.
    pub fn is_done(&self, state: BlobImportState) -> bool {
        self.total > 0 && self.received >= self.total && state == BlobImportState::Done
    }
}
