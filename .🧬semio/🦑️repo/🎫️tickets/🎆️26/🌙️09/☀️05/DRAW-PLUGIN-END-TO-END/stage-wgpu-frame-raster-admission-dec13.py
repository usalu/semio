"""🖼️ Stage generation-safe raster transfer into the unpublished prepared input."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
prepared = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared')
engine = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
paths = {
    'input': prepared / '📮️render-input-and-mailbox/🦀️.rs',
    'producer': prepared / '📤️staging/🎞️raster-reservation-and-producer/🦀️.rs',
    'frame': engine / '🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {key: path.read_bytes() for key, path in paths.items()}
sources = {key: data.decode() for key, data in raw.items()}

def replace(key, anchor, update):
    """🔏 Replace a unique authored span."""
    body = sources[key]
    if '\r\n' in body:
        anchor, update = (s.replace('\n', '\r\n') for s in (anchor, update))
    assert body.count(anchor) == 1, (key, anchor)
    sources[key] = body.replace(anchor, update)

replace('producer', '''    pub fn bind_frame_generation(&mut self, generation: u64) -> bool {
        if generation == 0 || self.closing {
            return false;
        }
        match self.frame_generation {
            Some(current) => current == generation,
            None => {
                self.frame_generation = Some(generation);
                let Some(pages) = self.pages.as_mut() else { return false };
                pages.frame_generation = generation;
                true
            }
        }
    }''', '''    /// 🎟️ Checks that this producer still owns the pages it can bind to the frame.
    pub fn can_bind_frame_generation(&self, generation: u64) -> bool {
        generation != 0 && !self.closing && self.pages.as_ref().is_some_and(|pages| {
            match self.frame_generation {
                Some(current) => current == generation && pages.frame_generation == current,
                None => pages.frame_generation == 0,
            }
        })
    }

    pub fn bind_frame_generation(&mut self, generation: u64) -> bool {
        if !self.can_bind_frame_generation(generation) {
            return false;
        }
        let Some(pages) = self.pages.as_mut() else { return false };
        pages.frame_generation = generation;
        self.frame_generation = Some(generation);
        true
    }''')
replace('input', '    pub fn try_push_eviction(', '''    /// 🧷 Transfers a producer into this private input and binds its generation only after insertion.
    #[expect(clippy::result_large_err, reason = "Returns the exact unmodified producer on refusal.")]
    pub fn try_admit_frame_raster_producer(
        &mut self, producer: PreparedRasterProducer,
    ) -> Result<(), (PreparedRasterProducer, &'static str)> {
        if self.raster_producers.len().checked_add(self.uploads.len()).is_none_or(|items| items >= self.limits.max_upload_items) {
            return Err((producer, "frame raster upload item credits exceeded"));
        }
        if !producer.can_bind_frame_generation(self.preview_generation) {
            return Err((producer, "frame raster producer generation was stale"));
        }
        self.try_push_raster_producer(producer)
            .map_err(|producer| (producer, "frame raster producer fixed admission was refused"))?;
        let owner = self.raster_producers.last_mut().expect("newly admitted raster producer");
        assert!(owner.bind_frame_generation(self.preview_generation), "exclusive admission preserved producer generation");
        Ok(())
    }

    pub fn try_push_eviction(''')
replace('frame', 'let Ok(mut producer) = checked_out.take() else {', 'let Ok(producer) = checked_out.take() else {')
body = sources['frame']
start = body.index('                        let Some(upload_items) = input.raster_producers.len()')
end = body.index('                        AppFrameTransactionStep::Pending', start)
replace('frame', body[start:end].replace('\r\n', '\n'), '''                        if let Err((producer, fault)) = input.try_admit_frame_raster_producer(producer) {
                            if let Err(mut returned) = cursor.retain_rejected(producer) {
                                returned.begin_close();
                                self.raster_rejected = Some(returned);
                            }
                            runtime.record_frame_fault(fault);
                            self.phase = AppFrameTransactionPhase::Terminal;
                            return AppFrameTransactionStep::Fault;
                        }
''')
bases = {path.as_posix(): sha256(raw[key]).hexdigest() for key, path in paths.items()}
manifest = dict(version=1, id='wgpu-frame-raster-admission-dec13', lane='agent',
                title='Admit Raster Producers Into Their Private Frame Before Binding', bases=bases)
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
entries.update(('tree/' + path.as_posix(), sources[key].encode()) for key, path in paths.items())
out = ticket / '🗑️generated' / 'wgpu-frame-raster-admission-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(out.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))
