//! 🌱️ Retained canonical genesis framing over borrowed initial bytes and exact member identities.

use semio_os_store_envelope::owner::OwnerRef;
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_value::{ByteReadSource, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use std::mem::ManuallyDrop;

pub struct MemberGenesisEnvelopeSource<'a, R: ByteReadSource + ?Sized = [u8]> {
    pub schema: &'a str,
    pub expected: &'a ArtifactRef,
    pub owner: &'a OwnerRef,
    pub initial_pack: &'a R,
}

impl<R: ByteReadSource + ?Sized> Copy for MemberGenesisEnvelopeSource<'_, R> {}
impl<R: ByteReadSource + ?Sized> Clone for MemberGenesisEnvelopeSource<'_, R> {
    fn clone(&self) -> Self { *self }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberGenesisEnvelopeProgress {
    pub processed_bytes: usize,
    pub written_bytes: usize,
    pub retained_capacity_bytes: usize,
    pub complete: bool,
}

#[derive(Clone, Copy, Default)]
struct IdPlan { dictionary: usize, prefix_len: usize, uuid: Option<[u8; 16]>, ready: bool }

struct GenesisEncoder {
    uri: ManuallyDrop<Option<Vec<u8>>>,
    source_seal: Option<[(usize, usize); 13]>,
    ids: [IdPlan; 8],
    dictionary: [usize; 8],
    dictionary_len: usize,
    initial_dictionary_len: usize,
    field: usize,
    comparison: usize,
    comparison_byte: usize,
    output_position: usize,
    record: usize,
    frame_position: usize,
    records_len: u64,
    record_count: u32,
    crc: protocol::codec::Crc32cCursor,
    frame_hash: semio_framework_hash::Hasher,
    chain_hash: semio_framework_hash::Hasher,
    closed: bool,
}

#[derive(Clone, Copy)]
pub struct DocumentGenesisSprSource<'a> {
    pub schema: &'a str,
    pub expected: &'a ArtifactRef,
    pub owner: Option<&'a OwnerRef>,
}

struct GenesisSource<'a, R: ByteReadSource + ?Sized> {
    schema: &'a str,
    expected: &'a ArtifactRef,
    owner: Option<&'a OwnerRef>,
    initial_pack: Option<&'a R>,
}

impl<R: ByteReadSource + ?Sized> Copy for GenesisSource<'_, R> {}
impl<R: ByteReadSource + ?Sized> Clone for GenesisSource<'_, R> {
    fn clone(&self) -> Self { *self }
}

impl<'a, R: ByteReadSource + ?Sized> MemberGenesisEnvelopeSource<'a, R> {
    fn genesis(self) -> GenesisSource<'a, R> {
        GenesisSource { schema: self.schema, expected: self.expected, owner: Some(self.owner), initial_pack: Some(self.initial_pack) }
    }

    pub fn seal(&self) -> [(usize, usize); 13] { self.genesis().seal() }
}

impl<'a> DocumentGenesisSprSource<'a> {
    /// 🔐️ Seals the exact borrowed identity and optional owner fields.
    pub fn seal(&self) -> [(usize, usize); 13] { self.genesis().seal() }

    fn genesis(self) -> GenesisSource<'a, [u8]> {
        GenesisSource { schema: self.schema, expected: self.expected, owner: self.owner, initial_pack: None }
    }
}

fn fault(message: &str) -> ValueError { ValueError::new(ValueRefusalKind::InvariantViolated, message) }
fn width(mut value: usize) -> usize { let mut count = 1; while value >= 128 { count += 1; value >>= 7; } count }
fn varint(value: usize, index: usize) -> u8 { let rest = value >> (index * 7); (rest as u8 & 127) | if rest >= 128 { 128 } else { 0 } }

impl<R: ByteReadSource + ?Sized> GenesisSource<'_, R> {
    fn parent_parts(&self) -> [&[u8]; 7] {
        let Some(owner) = self.owner else { return [&[]; 7] };
        [owner.parent.artifact_id.as_bytes(), b"!", owner.parent.dialect.artifact_kind.as_bytes(), b"@", owner.parent.dialect.standard.as_bytes(), b"/", owner.parent.dialect.subset.as_bytes()]
    }

    fn uri_len(&self) -> Option<usize> { self.parent_parts().iter().try_fold(0usize, |length, part| length.checked_add(part.len())) }

    fn composition_start(&self) -> usize { if self.owner.is_some() { 2 } else { 5 } }

    fn seal(&self) -> [(usize, usize); 13] {
        let (slot, child_id, parent, kind, standard, subset) = self.owner.map_or(("", "", "", "", "", ""), |owner| {
            (owner.slot.as_str(), owner.child_id.as_str(), owner.parent.artifact_id.as_str(), owner.parent.dialect.artifact_kind.as_str(), owner.parent.dialect.standard.as_str(), owner.parent.dialect.subset.as_str())
        });
        let fields = [self.schema, &self.expected.artifact_id, &self.expected.dialect.artifact_kind, &self.expected.dialect.standard, &self.expected.dialect.subset, slot, child_id, parent, kind, standard, subset, "", ""];
        let mut seal = fields.map(|field| (field.as_ptr() as usize, field.len()));
        if let Some(pack) = self.initial_pack {
            let address = pack.contiguous_bytes().map_or_else(|| std::ptr::from_ref(pack).cast::<()>() as usize, |bytes| bytes.as_ptr() as usize);
            seal[11] = (address, pack.byte_len());
        }
        seal[12] = (usize::from(self.owner.is_some()), usize::from(self.initial_pack.is_some()));
        seal
    }
}

impl GenesisEncoder {
    fn new() -> Self {
        Self { uri: ManuallyDrop::new(None), source_seal: None, ids: [IdPlan::default(); 8], dictionary: [0; 8], dictionary_len: 0, initial_dictionary_len: 0, field: 0, comparison: 0, comparison_byte: 0, output_position: 0, record: 0, frame_position: 0, records_len: 0, record_count: 0, crc: protocol::codec::Crc32cCursor::new(), frame_hash: semio_framework_hash::Hasher::new(), chain_hash: semio_framework_hash::Hasher::new(), closed: false }
    }

    /// 📐️ Names the one URI allocation before the original source may be copied.
    fn next_capacity_byte_demand<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>) -> Option<usize> { if self.closed || self.source_seal.is_some() { Some(0) } else { source.uri_len() } }

    /// 🧬️ Borrows the complete URI assembled only from valid UTF-8 source strings and ASCII delimiters.
    fn fields<'a, R: ByteReadSource + ?Sized>(&'a self, source: GenesisSource<'a, R>) -> Result<[&'a str; 8], ValueError> {
        let (parent, slot, child_id) = if let Some(owner) = source.owner {
            let bytes = self.uri.as_ref().ok_or_else(|| fault("genesis URI capacity remains unadmitted"))?;
            if Some(bytes.len()) != source.uri_len() { return Err(fault("genesis URI bytes are not complete")); }
            (unsafe { std::str::from_utf8_unchecked(bytes) }, owner.slot.as_str(), owner.child_id.as_str())
        } else {
            ("", "", "")
        };
        Ok([&source.expected.artifact_id, source.schema, parent, slot, child_id, &source.expected.dialect.artifact_kind, &source.expected.dialect.standard, &source.expected.dialect.subset])
    }

    /// ⛽️ Names indivisible fixed identifier parsing work separately from streaming bytes.
    fn next_copy_byte_demand<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>) -> Result<usize, ValueError> {
        if self.closed { return Ok(0); }
        self.verify_source(source.seal())?;
        if self.source_seal.is_none() || Some(self.uri.as_ref().map_or(0, Vec::len)) != source.uri_len() { return Ok(1); }
        if self.field < 8 && !self.ids[self.field].ready { return Ok(self.fields(source)?[self.field].len().min(38).max(1)); }
        Ok(usize::from(self.record < 5))
    }

    fn dictionary_payload_len<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>, start: usize, end: usize) -> Result<usize, ValueError> {
        let mut length = 1 + width(start) + width(end - start);
        for index in start..end { let size = self.ids[self.dictionary[index]].prefix_len; length += width(size) + size; }
        let _ = source;
        Ok(length)
    }

    fn payload_len<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>, record: usize) -> Result<usize, ValueError> {
        Ok(match record {
            0 => self.dictionary_payload_len(source, 0, self.initial_dictionary_len)?,
            1 => 1 + (0..2).map(|field| 1 + width(self.ids[field].dictionary) + usize::from(self.ids[field].uuid.is_some()) * 16).sum::<usize>(),
            2 => self.dictionary_payload_len(source, self.initial_dictionary_len, self.dictionary_len)?,
            3 => 2 + (source.composition_start()..8).map(|field| 1 + width(self.ids[field].dictionary) + usize::from(self.ids[field].uuid.is_some()) * 16).sum::<usize>(),
            4 => semio_os_spr::format::COMMIT_PAYLOAD_LEN,
            _ => return Err(fault("genesis record cursor exceeded its canonical plan")),
        })
    }

    fn frame_len<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>, record: usize) -> Result<usize, ValueError> { let body = self.payload_len(source, record)? + 2; Ok(width(body) + body + 8) }

    /// 📏️ Exposes exact output capacity after the borrowed dictionary comparisons finish.
    fn encoded_length<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>) -> Result<Option<usize>, ValueError> {
        self.verify_source(source.seal())?;
        if self.field != 8 { return Ok(None); }
        let mut length = semio_os_spr::format::HEADER_SIZE;
        if let Some(pack) = source.initial_pack {
            length = length.checked_add(width(pack.byte_len())).and_then(|length| length.checked_add(pack.byte_len())).ok_or_else(|| fault("genesis output length overflow"))?;
        }
        for record in 0..5 { if record != 2 || self.initial_dictionary_len != self.dictionary_len { length = length.checked_add(self.frame_len(source, record)?).ok_or_else(|| fault("genesis output length overflow"))?; } }
        Ok(Some(length))
    }

    fn payload_byte<R: ByteReadSource + ?Sized>(&self, source: GenesisSource<'_, R>, record: usize, mut position: usize) -> Result<u8, ValueError> {
        if record == 4 {
            return Ok(semio_os_spr::format::write_commit_payload(1, 0, self.records_len, self.record_count, self.chain_hash.finalize().as_bytes())[position]);
        }
        let fields = self.fields(source)?;
        if record == 0 || record == 2 {
            let (start, end) = if record == 0 { (0, self.initial_dictionary_len) } else { (self.initial_dictionary_len, self.dictionary_len) };
            if position == 0 { return Ok(1); } position -= 1;
            for value in [start, end - start] { let size = width(value); if position < size { return Ok(varint(value, position)); } position -= size; }
            for index in start..end {
                let field = self.dictionary[index];
                let length = self.ids[field].prefix_len;
                if position < width(length) { return Ok(varint(length, position)); } position -= width(length);
                if position < length { return Ok(fields[field].as_bytes()[position]); } position -= length;
            }
        } else {
            if position == 0 { return Ok(1); } position -= 1;
            if record == 3 { if position == 0 { return Ok(2 | u8::from(source.owner.is_some())); } position -= 1; }
            for field in if record == 1 { 0..2 } else { source.composition_start()..8 } {
                let id = self.ids[field];
                if position == 0 { return Ok(if id.uuid.is_some() { 2 } else { 1 }); } position -= 1;
                if position < width(id.dictionary) { return Ok(varint(id.dictionary, position)); } position -= width(id.dictionary);
                if let Some(uuid) = id.uuid { if position < 16 { return Ok(uuid[position]); } position -= 16; }
            }
        }
        Err(fault("genesis payload cursor exceeded its exact borrowed record"))
    }

    fn write_byte<R: ByteReadSource + ?Sized>(&mut self, source: GenesisSource<'_, R>) -> Result<u8, ValueError> {
        let pack_length = source.initial_pack.map_or(0, ByteReadSource::byte_len);
        let pack_prefix = source.initial_pack.map_or(0, |_| width(pack_length));
        let spr_start = pack_prefix + pack_length;
        let position = self.output_position;
        let byte = if position < pack_prefix { varint(pack_length, position) }
        else if position < spr_start { source.initial_pack.and_then(|pack| pack.byte_at(position - pack_prefix)).ok_or_else(|| fault("genesis Pack byte source ended early"))? }
        else if position < spr_start + semio_os_spr::format::HEADER_SIZE {
            let header = semio_os_spr::format::build_header_bytes(semio_os_spr::REQUIRED_HASH_CHAIN, semio_os_spr::OPTIONAL_CANONICAL);
            if position == spr_start { self.chain_hash.update(semio_framework_hash::hash(&header).as_bytes()); }
            header[position - spr_start]
        } else {
            if self.record == 2 && self.dictionary_len == self.initial_dictionary_len { self.record += 1; }
            let payload = self.payload_len(source, self.record)?;
            let body = payload + 2;
            let prefix = width(body);
            let length = prefix + body + 8;
            if self.frame_position == 0 { self.crc = protocol::codec::Crc32cCursor::new(); self.frame_hash = semio_framework_hash::Hasher::new(); }
            let relative = self.frame_position;
            let byte = if relative < prefix { varint(body, relative) }
            else if relative == prefix { [semio_os_spr::REC_STR_DICT, semio_os_spr::REC_DOC, semio_os_spr::REC_STR_DICT, semio_os_spr::REC_COMPOSITION, semio_os_spr::REC_COMMIT][self.record] }
            else if relative == prefix + 1 { if self.record == 3 { 0 } else { semio_os_spr::wire::FRAME_FLAG_CRITICAL } }
            else if relative < prefix + body { self.payload_byte(source, self.record, relative - prefix - 2)? }
            else if relative < prefix + body + 4 { self.crc.finish().to_le_bytes()[relative - prefix - body] }
            else { u32::try_from(length).map_err(|_| fault("genesis frame exceeds canonical back length"))?.to_le_bytes()[relative - prefix - body - 4] };
            self.frame_hash.update(&[byte]);
            if relative >= prefix && relative < prefix + body { self.crc.update_page(&[byte]); }
            self.frame_position += 1;
            if self.frame_position == length {
                if self.record != 4 { self.chain_hash.update(self.frame_hash.finalize().as_bytes()); self.records_len += length as u64; self.record_count += 1; }
                self.frame_position = 0;
                self.record += 1;
            }
            byte
        };
        self.output_position += 1;
        Ok(byte)
    }

    fn verify_source(&self, seal: [(usize, usize); 13]) -> Result<(), ValueError> {
        if self.source_seal.is_some_and(|prior| prior != seal) {
            return Err(fault("genesis encoder requires its exact original borrowed source"));
        }
        Ok(())
    }

    fn finish_field<R: ByteReadSource + ?Sized>(&mut self, source: GenesisSource<'_, R>, index: usize) {
        self.ids[self.field].dictionary = index;
        self.field += 1;
        self.comparison = 0;
        self.comparison_byte = 0;
        if self.field == 2 {
            self.initial_dictionary_len = self.dictionary_len;
            self.field = source.composition_start();
        }
    }

    /// 🧵️ Copies or compares only the granted work prefix and streams into already admitted caller storage.
    fn encode_step<R: ByteReadSource + ?Sized>(&mut self, source: GenesisSource<'_, R>, output: &mut [u8], grant: RetainedCloneGrant) -> Result<MemberGenesisEnvelopeProgress, ValueError> {
        let mut progress = MemberGenesisEnvelopeProgress::default();
        if self.closed { return Err(fault("genesis encoder is already retired")); }
        if grant.maximum_items == 0 { return Ok(progress); }
        if source.initial_pack.is_some_and(|pack| pack.byte_len() == 0) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "member genesis requires the original nonempty initial pack")); }
        let seal = source.seal();
        self.verify_source(seal)?;
        let uri_length = source.uri_len().ok_or_else(|| fault("genesis parent URI length overflow"))?;
        if self.source_seal.is_none() {
            if grant.maximum_capacity_bytes < uri_length { return Ok(progress); }
            if uri_length != 0 { *self.uri = Some(Vec::with_capacity(uri_length)); }
            self.source_seal = Some(seal);
            progress.retained_capacity_bytes = uri_length;
            return Ok(progress);
        }
        let mut remaining = grant.maximum_copy_bytes;
        while self.uri.as_ref().map_or(0, Vec::len) < uri_length && remaining != 0 {
            let mut position = self.uri.as_ref().unwrap().len();
            for part in source.parent_parts() { if position < part.len() { self.uri.as_mut().unwrap().push(part[position]); break; } position -= part.len(); }
            remaining -= 1;
            progress.processed_bytes += 1;
        }
        if self.uri.as_ref().map_or(0, Vec::len) != uri_length { return Ok(progress); }
        while self.field < 8 && remaining != 0 {
            let field = self.field;
            if !self.ids[field].ready {
                let fields = self.fields(source)?;
                let text = fields[field];
                let cost = text.len().min(38).max(1);
                if remaining < cost { return Ok(progress); }
                let parsed = semio_os_spr::scalar::split_prefix_uuid(text);
                let (prefix_len, uuid) = parsed.map_or((text.len(), None), |(prefix, uuid)| (prefix.len(), Some(uuid)));
                self.ids[field] = IdPlan { prefix_len, uuid, ready: true, dictionary: 0 };
                remaining -= cost;
                progress.processed_bytes += cost;
                continue;
            }
            if self.comparison == self.dictionary_len {
                let index = self.dictionary_len;
                self.dictionary[index] = field;
                self.dictionary_len += 1;
                self.finish_field(source, index);
            } else {
                let other = self.dictionary[self.comparison];
                let length = self.ids[field].prefix_len;
                if length != self.ids[other].prefix_len { self.comparison += 1; self.comparison_byte = 0; }
                else if self.comparison_byte == length {
                    self.finish_field(source, self.comparison);
                } else {
                    let fields = self.fields(source)?;
                    if fields[field].as_bytes()[self.comparison_byte] == fields[other].as_bytes()[self.comparison_byte] { self.comparison_byte += 1; }
                    else { self.comparison += 1; self.comparison_byte = 0; }
                }
            }
            remaining -= 1;
            progress.processed_bytes += 1;
        }
        if self.field != 8 { return Ok(progress); }
        let length = self.encoded_length(source)?.unwrap();
        while self.output_position < length && progress.written_bytes < output.len() && remaining != 0 {
            output[progress.written_bytes] = self.write_byte(source)?;
            progress.written_bytes += 1;
            progress.processed_bytes += 1;
            remaining -= 1;
        }
        progress.complete = self.output_position == length;
        Ok(progress)
    }

    fn next_close_byte_demand(&self) -> usize { self.uri.as_ref().map_or(0, Vec::capacity) }

    /// ♻️ Releases the URI backing in one wholly funded turn after output transfer or cancellation.
    fn close_granted(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        let bytes = self.next_close_byte_demand();
        if self.uri.is_none() { self.closed = true; return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 || grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        drop(self.uri.take());
        self.closed = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }))
    }

    fn terminal_is_empty(&self) -> bool { self.uri.is_none() }
}

impl Drop for GenesisEncoder {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "member genesis encoder retains its URI until exact bounded close"); }
}

/// 🪆️ Frames a member’s initial Pack and owned edit-free history.
pub struct MemberGenesisEnvelopeEncoder(GenesisEncoder);

impl Default for MemberGenesisEnvelopeEncoder { fn default() -> Self { Self::new() } }

impl MemberGenesisEnvelopeEncoder {
    pub fn new() -> Self { Self(GenesisEncoder::new()) }
    pub fn next_capacity_byte_demand<R: ByteReadSource + ?Sized>(&self, source: MemberGenesisEnvelopeSource<'_, R>) -> Option<usize> { self.0.next_capacity_byte_demand(source.genesis()) }
    pub fn next_copy_byte_demand<R: ByteReadSource + ?Sized>(&self, source: MemberGenesisEnvelopeSource<'_, R>) -> Result<usize, ValueError> { self.0.next_copy_byte_demand(source.genesis()) }
    pub fn encoded_length<R: ByteReadSource + ?Sized>(&self, source: MemberGenesisEnvelopeSource<'_, R>) -> Result<Option<usize>, ValueError> { self.0.encoded_length(source.genesis()) }
    pub fn encode_step<R: ByteReadSource + ?Sized>(&mut self, source: MemberGenesisEnvelopeSource<'_, R>, output: &mut [u8], grant: RetainedCloneGrant) -> Result<MemberGenesisEnvelopeProgress, ValueError> { self.0.encode_step(source.genesis(), output, grant) }
    pub fn next_close_byte_demand(&self) -> usize { self.0.next_close_byte_demand() }
    pub fn close_granted(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> { self.0.close_granted(grant) }
    pub fn terminal_is_empty(&self) -> bool { self.0.terminal_is_empty() }
}

/// 📃️ Streams only the canonical edit-free document history and its optional owner.
pub struct DocumentGenesisSprEncoder(GenesisEncoder);

impl Default for DocumentGenesisSprEncoder { fn default() -> Self { Self::new() } }

impl DocumentGenesisSprEncoder {
    pub fn new() -> Self { Self(GenesisEncoder::new()) }
    pub fn next_capacity_byte_demand(&self, source: DocumentGenesisSprSource<'_>) -> Option<usize> { self.0.next_capacity_byte_demand(source.genesis()) }
    pub fn next_copy_byte_demand(&self, source: DocumentGenesisSprSource<'_>) -> Result<usize, ValueError> { self.0.next_copy_byte_demand(source.genesis()) }
    pub fn encoded_length(&self, source: DocumentGenesisSprSource<'_>) -> Result<Option<usize>, ValueError> { self.0.encoded_length(source.genesis()) }
    pub fn encode_step(&mut self, source: DocumentGenesisSprSource<'_>, output: &mut [u8], grant: RetainedCloneGrant) -> Result<MemberGenesisEnvelopeProgress, ValueError> { self.0.encode_step(source.genesis(), output, grant) }
    pub fn next_close_byte_demand(&self) -> usize { self.0.next_close_byte_demand() }
    pub fn close_granted(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> { self.0.close_granted(grant) }
    pub fn terminal_is_empty(&self) -> bool { self.0.terminal_is_empty() }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
