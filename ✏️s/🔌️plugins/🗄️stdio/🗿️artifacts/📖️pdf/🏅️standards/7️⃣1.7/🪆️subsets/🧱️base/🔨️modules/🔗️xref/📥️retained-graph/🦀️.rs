//! 📥️ Materializes retained PDF objects in authored order under the source's allocation and work grants.

use semio_framework_value::{ByteReadRange, ByteReadSource};
use crate::standards::v1_7::subsets::base::io::text::snapshot::retained_text::{RetainedTextCursor, RetainedTextGrant, RetainedTextReceipt, RetainedTextStatus};
use super::interpreted_streams::InterpretedStreamCursor;
use crate::standards::v1_7::subsets::base::modules::lexer::{CosGrant, CosLimits, CosReceipt, CosStatus, PdfCosCursor, PdfHeader, PdfIndirectLengthCursor, PdfStreamDictionaryCursor, StreamSpan};
use crate::standards::v1_7::subsets::base::schema::snapshot::{ObjRef, PdfDictEntry, PdfEncryption, PdfIndirectObject, PdfObject, PdfStreamBytes, PdfStreamFilter};
use crate::standards::v1_7::subsets::base::modules::xref::{GraphMaterializationEvent, NormalProjection, NormalProjectionCursor, NormalProjectionEvent, ObjectStreamCursor, ObjectStreamEvent, PdfFileStructure, PdfFileStructureCursor, PdfFileStructureEvent, PdfFileStructureReceipt, RetainedGraphBuilder, StructuredTrailer, XrefEntry, XrefFileOrderCursor, XrefFileOrderEvent, XrefIndex, XrefIndexLookup, XrefIndexReceipt, XrefIndexStatus, XrefStreamError, XrefTrailerCursor, WRITER_TRAILER_KEYS};
use semio_s_artifact_stdio_pdf_inferences::standards::v1_7::subsets::base::modules::filters::{DecodedStreamData, PdfDecodedStreamCursor, StreamDataGrant, StreamDataReceipt, StreamDataStatus};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphImportEvent { More, Object, Complete, NeedsAllocation { bytes: usize }, NeedsRelease { bytes: usize }, Cancelled, Closed }

pub struct GraphImportReceipt {
    pub event: Result<GraphImportEvent, XrefStreamError>,
    pub work: usize,
    pub allocated_bytes: usize,
    pub released_bytes: usize,
}

pub struct ImportedGraph {
    pub objects: Vec<PdfIndirectObject>,
    pub positions: XrefIndex,
}


/// 🧹️ Retires a transferred graph when its enclosing document import ends before publishing.
#[derive(Default)]
pub struct ImportedGraphRetirement {
    current: Option<RetiringValue>,
    closing_positions: bool,
}

impl ImportedGraphRetirement {
    pub fn close_step(&mut self, graph: &mut ImportedGraph, grant: CosGrant) -> GraphImportReceipt {
        if grant.work == 0 { return more(0); }
        if let Some(current) = self.current.as_mut() {
            let mut step = current.advance(grant);
            if matches!(step.event, Ok(GraphImportEvent::Closed)) {
                self.current = None;
                step.event = Ok(GraphImportEvent::More);
            }
            return step;
        }
        if let Some(object) = graph.objects.pop() {
            self.current = Some(RetiringValue::new(object.value));
            return more(1);
        }
        if graph.objects.capacity() != 0 { return release(&mut graph.objects, grant); }
        if !self.closing_positions {
            graph.positions.begin_close();
            self.closing_positions = true;
            return more(1);
        }
        let step = graph.positions.close_step(grant);
        let event = step.status.map_err(XrefStreamError::Structure).map(|status| match status {
            XrefIndexStatus::Closed => GraphImportEvent::Closed,
            XrefIndexStatus::NeedsRelease { bytes } => GraphImportEvent::NeedsRelease { bytes },
            _ => GraphImportEvent::More,
        });
        GraphImportReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
    }
}

enum Phase { Reserve, Order, Schedule(u32), Normal, TakeNormal, CloseNormal, RawStream, DecodeObjectStream, StreamHeader, Member, Publish, CloseOrder, Complete, Closing, Closed }

struct RawStream {
    span: StreamSpan,
    dictionary: PdfStreamDictionaryCursor,
    bytes: PdfStreamBytes,
}

impl RawStream {
    /// 📄️ Whether the next unit only moves encoded body bytes into reserved pages (or reserves the next page), at most one byte of copy per byte.
    fn copies_body_bytes(&self) -> bool { self.bytes.len() < self.span.end.saturating_sub(self.span.start) }
}

struct ObjectStream {
    number: u32,
    bytes: PdfStreamBytes,
    header: ObjectStreamHeader,
    members: Option<ObjectStreamCursor>,
}

struct EncryptedObjectStream {
    dict: Vec<PdfDictEntry>,
    encoded: PdfStreamBytes,
    decoder: Option<PdfDecodedStreamCursor>,
    decoded: Option<DecodedStreamData>,
}

impl EncryptedObjectStream {
    fn retire_input(&mut self, grant: CosGrant) -> Option<GraphImportReceipt> {
        if let Some(decoder) = self.decoder.as_mut() {
            decoder.begin_close();
            let step = decoder.close_step(stream_decode_grant(grant));
            if step.status == Ok(StreamDataStatus::Closed) { self.decoder = None; }
            return Some(stream_decode_receipt(step));
        }
        if !self.encoded.retained_bytes().terminal_is_empty() { return Some(release_paged(&mut self.encoded, grant)); }
        None
    }
}

struct ObjectStreamHeader {
    fields: Vec<PdfDictEntry>,
    field: usize,
    count: Option<usize>,
    first: Option<usize>,
}

impl ObjectStreamHeader {
    fn new(fields: Vec<PdfDictEntry>) -> Self {
        Self { fields, field: 0, count: None, first: None }
    }

    fn advance(&mut self) -> bool {
        let Some(field) = self.fields.get(self.field) else { return false; };
        self.field += 1;
        let slot = match field.key.as_str() { "N" => &mut self.count, "First" => &mut self.first, _ => return true };
        if slot.is_none() { *slot = field.value.as_i64().and_then(|number| usize::try_from(number).ok()); }
        true
    }

    fn fields(&self) -> Option<(usize, usize)> { Some((self.count?, self.first?)) }
}

#[path = "📏️compressed-length/🦀️.rs"]
mod compressed_length;
use compressed_length::CompressedLength;
mod security {
    //! 🔑️ Authenticates the standard security dictionary before stream filters see any bytes.

    use semio_framework_value::ByteReadSource;
    use crate::standards::v1_7::subsets::base::{
        modules::{encryption::{Decryptor, open_standard_security}, lexer::frame_indirect_with_length, xref::{PdfFileStructure, XrefEntry}},
        schema::snapshot::{ObjRef, PdfDictEntry, PdfEncryption, PdfObject},
    };

    pub(super) enum AuthError { Password, Structure }

    pub(super) struct GraphSecurity {
        cipher: Decryptor,
        pub(super) reference: Option<ObjRef>,
    }

    impl GraphSecurity {
        const MAX_DICTIONARY_BYTES: usize = 4096;
        pub(super) const AUTHENTICATION_FRAME: usize = 192 * 1024;

        pub(super) fn authenticate(file: &PdfFileStructure, source: &(impl ByteReadSource + ?Sized), password: &str) -> Result<(Self, PdfEncryption), AuthError> {
            let encryption = file.trailer.get_inheritable("Encrypt").ok_or(AuthError::Structure)?;
            let id = file.trailer.get_inheritable("ID").and_then(PdfObject::as_array)
                .and_then(|ids| ids.first()).and_then(PdfObject::as_str_bytes).unwrap_or(&[]);
            if id.len() > Self::MAX_DICTIONARY_BYTES { return Err(AuthError::Structure); }
            let reference = encryption.as_ref();
            let parsed;
            let dictionary = if let Some(reference) = reference {
                let Some(&XrefEntry::Normal { offset, gen }) = file.index.get(&reference.num) else { return Err(AuthError::Structure) };
                if gen != reference.gen { return Err(AuthError::Structure); }
                let mut bytes = [0; Self::MAX_DICTIONARY_BYTES];
                let length = source.read_bytes(file.origin.checked_add(offset).ok_or(AuthError::Structure)?, &mut bytes);
                let object = frame_indirect_with_length(&bytes[..length], 0, &mut |_| None).map_err(|_| AuthError::Structure)?;
                if object.id != reference || object.stream.is_some() { return Err(AuthError::Structure); }
                parsed = object.value;
                &parsed
            } else { encryption };
            let PdfObject::Dict(dictionary) = dictionary else { return Err(AuthError::Structure) };
            if dictionary_capacity(dictionary) > Self::AUTHENTICATION_FRAME / 2 { return Err(AuthError::Structure); }
            let (cipher, encryption) = open_standard_security(dictionary, id, password).map_err(|error| {
                if super::super::protected_open::secret_refusal(&error) { AuthError::Password } else { AuthError::Structure }
            })?;
            Ok((Self { cipher, reference }, encryption))
        }

        pub(super) fn key_bytes(&self) -> usize { self.cipher.retained_key_bytes() }

        pub(super) fn decrypt(&self, value: PdfObject, id: ObjRef) -> PdfObject {
            self.cipher.decrypt_object(value, id.num, id.gen)
        }
    }

    pub(super) fn capacity(value: &PdfObject) -> usize {
        match value {
            PdfObject::Str(bytes) => bytes.capacity(),
            PdfObject::Array(values) => values.capacity() * size_of::<PdfObject>() + values.iter().map(capacity).sum::<usize>(),
            PdfObject::Dict(entries) => dictionary_capacity(entries),
            PdfObject::Stream { dict, data, .. } => dictionary_capacity(dict) + data.retained_bytes().allocated_bytes(),
            _ => 0,
        }
    }

    fn dictionary_capacity(entries: &Vec<PdfDictEntry>) -> usize {
        entries.capacity() * size_of::<PdfDictEntry>()
            + entries.iter().map(|entry| capacity(&entry.value)).sum::<usize>()
    }
}
use security::{AuthError, GraphSecurity};

struct RetiringValue {
    body: PdfStreamBytes,
    filters: Vec<PdfStreamFilter>,
    tree: PdfCosCursor,
}

impl RetiringValue {
    fn new(value: PdfObject) -> Self {
        let (body, filters, tree) = match value {
            PdfObject::Stream { data, filters, dict } => (data, filters, PdfCosCursor::retire_dictionary(dict)),
            value => (PdfStreamBytes::default(), Vec::new(), PdfCosCursor::retire_parsed_value(value)),
        };
        Self { body, filters, tree }
    }

    fn advance(&mut self, grant: CosGrant) -> GraphImportReceipt {
        if !self.tree.terminal_is_empty() { return cos(self.tree.close_step(grant)); }
        if !self.body.retained_bytes().terminal_is_empty() { return release_paged(&mut self.body, grant); }
        if let Some(filter) = self.filters.last() {
            let bytes = match filter {
                PdfStreamFilter::Jbig2 { globals: Some(bytes) } => bytes.capacity(),
                PdfStreamFilter::Crypt { name: Some(name) } => name.capacity(),
                _ => 0,
            };
            if bytes > grant.release_bytes { return report(Ok(GraphImportEvent::NeedsRelease { bytes }), 0); }
            self.filters.pop();
            return released(bytes);
        }
        if self.filters.capacity() != 0 { return release(&mut self.filters, grant); }
        report(Ok(GraphImportEvent::Closed), 0)
    }
}

/// 🧭️ Holds the current stream, indirect length and unpublished object until their original backing can move or retire.
pub struct GraphImportCursor {
    phase: Phase,
    order: XrefFileOrderCursor,
    builder: RetainedGraphBuilder,
    normal: Option<Box<NormalProjectionCursor>>,
    length: Option<(ObjRef, PdfIndirectLengthCursor, Option<Option<usize>>)>,
    length_reference: Option<(ObjRef, XrefIndexLookup)>,
    compressed_length: Option<CompressedLength>,
    raw: Option<RawStream>,
    stream: Option<ObjectStream>,
    encrypted_stream: Option<EncryptedObjectStream>,
    current: ObjRef,
    pending: Option<PdfObject>,
    pending_sealed: bool,
    security: Option<GraphSecurity>,
    retiring: Option<RetiringValue>,
    maximum_stream_bytes: usize,
}

impl GraphImportCursor {
    pub fn new(maximum_objects: usize, maximum_stream_bytes: usize) -> Self {
        Self {
            phase: Phase::Reserve, order: XrefFileOrderCursor::default(), builder: RetainedGraphBuilder::new(maximum_objects),
            normal: None, length: None, length_reference: None, compressed_length: None, raw: None, stream: None, encrypted_stream: None, current: ObjRef { num: 0, gen: 0 },
            pending: None, pending_sealed: false, security: None, retiring: None, maximum_stream_bytes,
        }
    }

    /// ▶️ Advances the same source and index as the previous turn, with no source or object cloning.
    pub fn advance(&mut self, source: &(impl ByteReadSource + ?Sized), index: &XrefIndex, grant: CosGrant, cancelled: bool) -> GraphImportReceipt {
        use GraphImportEvent as Event;
        if cancelled { self.begin_close(); }
        match self.phase {
            Phase::Closing => return report(Ok(Event::Cancelled), 0),
            Phase::Closed => return report(Ok(Event::Closed), 0),
            Phase::Complete => return report(Ok(Event::Complete), 0),
            _ if grant.work == 0 => return report(Ok(Event::More), 0),
            _ => {}
        }
        if self.retiring.is_some() { return self.retire_value(grant); }
        if self.length.is_some() { return self.advance_length(source, grant); }
        if self.length_reference.is_some() { return self.find_length_source(index, grant); }
        if self.compressed_length.is_some() { return self.advance_compressed_length(source, index, grant); }
        match self.phase {
            Phase::Reserve | Phase::Publish => self.build_graph(grant),
            Phase::Order => {
                let step = self.order.advance(index, grant, false);
                if let Ok(XrefFileOrderEvent::Object(number)) = step.event { self.phase = Phase::Schedule(number); }
                if step.event == Ok(XrefFileOrderEvent::Complete) { self.phase = Phase::CloseOrder; self.order.begin_close(); }
                order(step)
            }
            Phase::Schedule(number) => self.schedule(index, number, grant),
            Phase::Normal => self.advance_normal(source, grant),
            Phase::TakeNormal => self.take_normal(),
            Phase::CloseNormal => self.close_normal(grant),
            Phase::RawStream => self.raw_stream(source, grant),
            Phase::DecodeObjectStream => self.decode_encrypted_object_stream(grant),
            Phase::StreamHeader => self.stream_header(),
            Phase::Member => self.member(grant),
            Phase::CloseOrder => {
                if self.stream.is_some() { return self.retire_stream(grant); }
                if self.normal.is_some() { return self.retire_normal(grant); }
                if let Some(step) = self.close_security(grant) { return step; }
                let step = self.order.close_step(grant);
                if step.event == Ok(XrefFileOrderEvent::Closed) { self.phase = Phase::Complete; }
                order(step)
            }
            _ => unreachable!(),
        }
    }

    fn schedule(&mut self, index: &XrefIndex, number: u32, grant: CosGrant) -> GraphImportReceipt {
        match index.get(&number).copied() {
            Some(XrefEntry::Normal { offset, gen }) => {
                if self.stream.is_some() { return self.retire_stream(grant); }
                self.current = ObjRef { num: number, gen };
                if self.security.as_ref().is_some_and(|security| security.reference == Some(self.current)) {
                    self.phase = Phase::Order;
                    return more(1);
                }
                if let Some(cursor) = self.normal.as_mut() {
                    if !cursor.restart(self.current, offset, CosLimits::default()) { return failed("the PDF object projection is still in flight"); }
                    self.phase = Phase::Normal;
                    return more(1);
                }
                let bytes = std::mem::size_of::<NormalProjectionCursor>();
                if bytes > grant.allocation_bytes { return report(Ok(GraphImportEvent::NeedsAllocation { bytes }), 0); }
                let cursor = NormalProjectionCursor::new(self.current, offset, CosLimits::default(), self.maximum_stream_bytes)
                    .keep_object_streams().keep_encrypted_streams(self.security.is_some());
                let Some(cursor) = admit_box(cursor) else { return failed("unable to allocate the PDF object projection"); };
                self.normal = Some(cursor);
                self.phase = Phase::Normal;
                return GraphImportReceipt { allocated_bytes: bytes, ..more(1) };
            }
            Some(XrefEntry::Compressed { stream_num, index }) => {
                let Some(stream) = self.stream.as_mut().filter(|stream| stream.number == stream_num) else {
                    return failed("object stream does not precede its indexed member");
                };
                let Some(members) = stream.members.as_mut() else { return failed("compressed PDF object has no decoded member source"); };
                if let Err(reason) = members.select(number, index) { return failed(reason); }
                self.current = ObjRef { num: number, gen: 0 };
                self.phase = Phase::Member;
            }
            None => return failed("ordered PDF object disappeared from its cross-reference index"),
        }
        more(1)
    }

    fn advance_normal(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant) -> GraphImportReceipt {
        let cursor = self.normal.as_mut().expect("original PDF object projection");
        let step = cursor.advance(source, grant, false);
        match step.event {
            Ok(NormalProjectionEvent::Complete) => self.phase = Phase::TakeNormal,
            Ok(NormalProjectionEvent::NeedsLength(reference)) => self.request_length(reference),
            _ => {}
        }
        projection(step)
    }

    fn request_length(&mut self, reference: ObjRef) {
        self.length_reference = Some((reference, XrefIndexLookup::new(reference.num)));
    }

    fn find_length_source(&mut self, index: &XrefIndex, grant: CosGrant) -> GraphImportReceipt {
        let (reference, lookup) = self.length_reference.as_mut().expect("PDF stream length reference lookup");
        let (work, entry) = lookup.advance(index, grant.work);
        let Some(entry) = entry else { return more(work); };
        let reference = *reference;
        self.length_reference = None;
        let carrier = self.compressed_length.as_ref().map(CompressedLength::stream_number);
        let owner = carrier.unwrap_or(self.current.num);
        let result = match entry {
            Some(XrefEntry::Normal { offset, gen }) if gen == reference.gen && reference.num != owner => {
                self.length = Some((reference, PdfIndirectLengthCursor::new(reference, offset), None));
                Ok(())
            }
            Some(XrefEntry::Compressed { .. }) if reference.gen == 0 && carrier.is_some() => {
                Err("PDF object stream length cannot be compressed")
            }
            Some(XrefEntry::Compressed { stream_num, index: member }) if reference.gen == 0 => {
                if stream_num == owner {
                    Err("PDF object stream cannot contain its own length")
                } else {
                    self.compressed_length = Some(CompressedLength::new(reference, stream_num, member));
                    Ok(())
                }
            }
            _ => self.waiting_length_projection().provide_length(reference, None),
        };
        report(result.map(|_| GraphImportEvent::More).map_err(XrefStreamError::Structure), work)
    }

    fn waiting_length_projection(&mut self) -> &mut NormalProjectionCursor {
        let waiting = if let Some(compressed) = self.compressed_length.as_mut() {
            compressed.projection.as_deref_mut()
        } else { self.normal.as_deref_mut() };
        waiting.expect("waiting PDF object")
    }

    fn advance_length(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant) -> GraphImportReceipt {
        let (reference, cursor, resolved) = self.length.as_mut().expect("original indirect PDF stream length");
        if let Some(length) = *resolved {
            let step = cursor.close_step(grant);
            if step.status == Ok(CosStatus::Closed) {
                let reference = *reference;
                self.length = None;
                let result = self.waiting_length_projection().provide_length(reference, length);
                if let Err(error) = result { return GraphImportReceipt { event: Err(XrefStreamError::Structure(error)), ..cos(step) }; }
            }
            return cos(step);
        }
        let mut step = cursor.advance_bytes(|position| source.byte_at(position), grant, false);
        match step.status {
            Ok(CosStatus::Complete { .. }) => { *resolved = Some(cursor.length()); cursor.begin_close(); }
            Err(_) => { *resolved = Some(None); cursor.begin_close(); step.status = Ok(CosStatus::More); }
            _ => {}
        }
        cos(step)
    }

    fn take_normal(&mut self) -> GraphImportReceipt {
        let cursor = self.normal.as_mut().expect("completed PDF object projection");
        match cursor.take() {
            Some(NormalProjection::Value(value)) => {
                self.pending = Some(value);
                self.pending_sealed = self.security.is_some();
            }
            Some(NormalProjection::ReferenceStream { dict, span }) => {
                self.raw = Some(RawStream { span, dictionary: PdfStreamDictionaryCursor::new(dict, false), bytes: PdfStreamBytes::default() });
            }
            Some(NormalProjection::ObjectStream(PdfObject::Stream { dict, data, filters })) => {
                self.stream = Some(ObjectStream { number: self.current.num, bytes: data, header: ObjectStreamHeader::new(dict), members: None });
                self.retiring = Some(RetiringValue::new(PdfObject::Stream { dict: Vec::new(), data: PdfStreamBytes::default(), filters }));
            }
            Some(NormalProjection::Omitted) => {}
            _ => return failed("completed PDF graph object was not transferable"),
        }
        cursor.begin_close();
        self.phase = Phase::CloseNormal;
        more(1)
    }

    /// ♻️ Closes the finished object's projection but keeps its box for the next normal object; the box itself retires once the order completes or the import closes.
    fn close_normal(&mut self, grant: CosGrant) -> GraphImportReceipt {
        let step = self.normal.as_mut().expect("closing PDF object projection").close_step(grant);
        if matches!(step.event, Ok(NormalProjectionEvent::Closed)) {
            let step = GraphImportReceipt { work: step.work.max(1), ..projection(step) };
            self.phase = if self.raw.is_some() { Phase::RawStream }
            else if self.stream.is_some() { Phase::StreamHeader }
            else if self.pending.is_some() { Phase::Publish }
            else { Phase::Order };
            return step;
        }
        projection(step)
    }

    fn retire_normal(&mut self, grant: CosGrant) -> GraphImportReceipt {
        retire_projection(&mut self.normal, grant)
    }

    fn raw_stream(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant) -> GraphImportReceipt {
        let raw = self.raw.as_mut().expect("preserved coded PDF stream");
        let Some(bytes) = raw.span.end.checked_sub(raw.span.start).and_then(|length| ByteReadRange::new(source, raw.span.start, length)) else { return failed("raw PDF stream source was replaced"); };
        let length = bytes.byte_len();
        if length > self.maximum_stream_bytes { return failed("retained PDF stream exceeds the declared byte ceiling"); }
        if raw.bytes.len() < length {
            if raw.bytes.cold_free_slots() == 0 {
                let page = match raw.bytes.cold_reservation_bytes() { Ok(page) => page, Err(error) => return report(Err(XrefStreamError::Decode(error)), 1) };
                if page > grant.allocation_bytes { return report(Ok(GraphImportEvent::NeedsAllocation { bytes: page }), 0); }
                return match raw.bytes.cold_reserve_page(page) {
                    Ok((allocated_bytes, released_bytes)) => GraphImportReceipt { allocated_bytes, released_bytes, ..more(1) },
                    Err(_) => failed("unable to allocate retained PDF stream"),
                };
            }
            let start = raw.bytes.len();
            let mut buffer = [0u8; 4096];
            let count = (length - start).min(grant.work).min(raw.bytes.cold_free_slots()).min(buffer.len());
            if bytes.read_bytes(start, &mut buffer[..count]) != count {
                return report(Err(XrefStreamError::Structure("raw PDF stream source lost an admitted fragment")), count);
            }
            raw.bytes.cold_push_slice(&buffer[..count]);
            return more(count);
        }
        let step = raw.dictionary.advance(grant, false);
        if matches!(step.status, Ok(CosStatus::Complete { .. })) {
            let mut raw = self.raw.take().expect("settled coded PDF stream");
            let dict = raw.dictionary.take_dictionary().expect("retained raw dictionary");
            self.pending = Some(PdfObject::Stream { dict, data: raw.bytes, filters: Vec::new() });
            self.pending_sealed = self.security.is_some();
            self.phase = Phase::Publish;
        }
        cos(step)
    }

    fn stream_header(&mut self) -> GraphImportReceipt {
        let stream = self.stream.as_mut().expect("decoded PDF object-stream owner");
        if stream.header.advance() { return more(1); }
        let Some((count, first)) = stream.header.fields() else { return failed("PDF object stream is missing N or First"); };
        stream.members = Some(ObjectStreamCursor::new(count, first, CosLimits::default()));
        self.retiring = retire_object_stream_header(&mut stream.header);
        self.phase = Phase::Order;
        more(1)
    }

    fn member(&mut self, grant: CosGrant) -> GraphImportReceipt {
        let stream = self.stream.as_mut().expect("original compressed PDF object source");
        let cursor = stream.members.as_mut().expect("selected PDF object-stream member");
        let step = cursor.advance(&stream.bytes, grant, false);
        match step.event {
            Ok(ObjectStreamEvent::Complete { .. }) => self.pending = cursor.take_value(),
            Ok(ObjectStreamEvent::Idle) if self.pending.is_some() => self.phase = Phase::Publish,
            _ => {}
        }
        object_stream(step)
    }

    fn build_graph(&mut self, grant: CosGrant) -> GraphImportReceipt {
        if self.pending_sealed {
            let value = self.pending.as_ref().expect("sealed PDF object awaiting decryption");
            let before = security::capacity(value);
            let needed = before.saturating_mul(4).saturating_add(4096);
            if before > grant.release_bytes { return report(Ok(GraphImportEvent::NeedsRelease { bytes: before }), 0); }
            if needed > grant.allocation_bytes { return report(Ok(GraphImportEvent::NeedsAllocation { bytes: needed }), 0); }
            let security = self.security.as_ref().expect("authenticated PDF object cipher");
            let value = security.decrypt(self.pending.take().expect("sealed PDF value"), self.current);
            let after = security::capacity(&value);
            self.pending = Some(value);
            self.pending_sealed = false;
            return GraphImportReceipt { allocated_bytes: after, released_bytes: before, ..more(1) };
        }
        if self.security.is_some() && self.pending.as_ref().is_some_and(|value| value.dict_get("Type").and_then(PdfObject::as_name) == Some("ObjStm")) {
            let Some(PdfObject::Stream { dict, data, .. }) = self.pending.take() else { return failed("PDF object stream has no stream body") };
            let decoder = PdfDecodedStreamCursor::new(self.maximum_stream_bytes, self.maximum_stream_bytes);
            self.encrypted_stream = Some(EncryptedObjectStream { dict, encoded: data, decoder: Some(decoder), decoded: None });
            self.phase = Phase::DecodeObjectStream;
            return more(1);
        }
        if let Some(value) = self.pending.take() {
            if let Err(object) = self.builder.offer(PdfIndirectObject { id: self.current, value }) {
                self.pending = Some(object.value);
                return failed("PDF object could not enter the retained graph");
            }
            return more(1);
        }
        let step = self.builder.advance(grant, false);
        let mut receipt = materialization(step);
        if matches!(receipt.event, Ok(GraphImportEvent::Object)) {
            if matches!(self.phase, Phase::Reserve) { receipt.event = Ok(GraphImportEvent::More); }
            self.phase = Phase::Order;
        }
        receipt
    }

    /// 📤️ Transfers the ordered objects and their position index on successful completion.
    pub fn take(&mut self) -> Option<ImportedGraph> {
        if !matches!(self.phase, Phase::Complete) { return None; }
        let (objects, positions) = self.builder.finish()?;
        self.phase = Phase::Closed;
        Some(ImportedGraph { objects, positions })
    }

    pub fn begin_close(&mut self) {
        if !matches!(self.phase, Phase::Closing | Phase::Closed) {
            self.order.begin_close();
            self.builder.begin_close();
            if let Some(normal) = self.normal.as_mut() { normal.begin_close(); }
            self.length_reference = None;
            if let Some((_, length, _)) = self.length.as_mut() { length.begin_close(); }
            if let Some(compressed) = self.compressed_length.as_mut() { compressed.begin_close(); }
            self.phase = Phase::Closing;
        }
    }

    pub fn close_step(&mut self, grant: CosGrant) -> GraphImportReceipt {
        use GraphImportEvent as Event;
        if matches!(self.phase, Phase::Closed) { return report(Ok(Event::Closed), 0); }
        if !matches!(self.phase, Phase::Closing) || grant.work == 0 { return more(0); }
        if let Some(step) = self.close_security(grant) { return step; }
        if self.retiring.is_some() { return self.retire_value(grant); }
        if let Some(stream) = self.encrypted_stream.as_mut() {
            if let Some(step) = stream.retire_input(grant) { return step; }
            let stream = self.encrypted_stream.take().expect("closing authenticated object stream");
            let (data, filters) = stream.decoded.map_or_else(|| (PdfStreamBytes::default(), Vec::new()), |value| (value.bytes, value.filters));
            self.retiring = Some(RetiringValue::new(PdfObject::Stream { dict: stream.dict, data, filters }));
            return more(1);
        }
        if let Some((_, length, _)) = self.length.as_mut() {
            let step = length.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.length = None; }
            return cos(step);
        }
        if self.compressed_length.is_some() { return self.close_compressed_length(grant); }
        if self.normal.is_some() { return self.retire_normal(grant); }
        if let Some(raw) = self.raw.as_mut() {
            if !raw.bytes.retained_bytes().terminal_is_empty() { return release_paged(&mut raw.bytes, grant); }
            let step = raw.dictionary.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.raw = None; }
            return cos(step);
        }
        if self.stream.is_some() { return self.retire_stream(grant); }
        if let Some(value) = self.pending.take().or_else(|| self.builder.take_retired_object().map(|object| object.value)) {
            self.retiring = Some(RetiringValue::new(value));
            return more(1);
        }
        let ordered = self.order.close_step(grant);
        if ordered.event != Ok(XrefFileOrderEvent::Closed) || ordered.work != 0 { return order(ordered); }
        let graph = self.builder.close_step(grant);
        if graph.event == Ok(GraphMaterializationEvent::Closed) {
            self.phase = Phase::Closed;
            return GraphImportReceipt { event: Ok(Event::Closed), ..materialization(graph) };
        }
        materialization(graph)
    }

    fn close_security(&mut self, grant: CosGrant) -> Option<GraphImportReceipt> {
        let bytes = self.security.as_ref()?.key_bytes();
        if bytes > grant.release_bytes { return Some(report(Ok(GraphImportEvent::NeedsRelease { bytes }), 0)); }
        self.security = None;
        Some(released(bytes))
    }

    fn decode_encrypted_object_stream(&mut self, grant: CosGrant) -> GraphImportReceipt {
        let stream = self.encrypted_stream.as_mut().expect("authenticated PDF object stream");
        if stream.decoded.is_some() {
            if let Some(step) = stream.retire_input(grant) { return step; }
            let EncryptedObjectStream { dict, decoded, .. } = self.encrypted_stream.take().expect("settled PDF object stream");
            let DecodedStreamData { bytes, filters } = decoded.expect("decoded PDF object stream");
            self.stream = Some(ObjectStream { number: self.current.num, bytes, header: ObjectStreamHeader::new(dict), members: None });
            self.retiring = Some(RetiringValue::new(PdfObject::Stream { dict: Vec::new(), data: PdfStreamBytes::default(), filters }));
            self.phase = Phase::StreamHeader;
            return more(1);
        }
        let decoder = stream.decoder.as_mut().expect("encrypted object stream decoder");
        let step = decoder.advance(&stream.dict, &stream.encoded, stream_decode_grant(grant), false);
        if step.status == Ok(StreamDataStatus::Complete) {
            stream.decoded = decoder.take_output();
            decoder.begin_close();
        }
        stream_decode_receipt(step)
    }

    fn retire_value(&mut self, grant: CosGrant) -> GraphImportReceipt {
        let mut step = self.retiring.as_mut().expect("PDF value retirement owner").advance(grant);
        if matches!(step.event, Ok(GraphImportEvent::Closed)) { self.retiring = None; step.event = Ok(GraphImportEvent::More); }
        step
    }

    fn retire_stream(&mut self, grant: CosGrant) -> GraphImportReceipt {
        let stream = self.stream.as_mut().expect("PDF object stream retirement owner");
        if let Some(members) = stream.members.as_mut() {
            members.begin_close();
            let step = members.close_step(grant);
            if step.event == Ok(ObjectStreamEvent::Closed) { stream.members = None; }
            return object_stream(step);
        }
        if stream.header.fields.capacity() != 0 {
            self.retiring = retire_object_stream_header(&mut stream.header);
            return more(1);
        }
        if !stream.bytes.retained_bytes().terminal_is_empty() { return release_paged(&mut stream.bytes, grant); }
        self.stream = None;
        more(1)
    }
}

fn retire_object_stream_header(header: &mut ObjectStreamHeader) -> Option<RetiringValue> {
    if header.fields.capacity() == 0 { return None; }
    Some(RetiringValue::new(PdfObject::Dict(std::mem::take(&mut header.fields))))
}

fn retire_projection(cursor: &mut Option<Box<NormalProjectionCursor>>, grant: CosGrant) -> GraphImportReceipt {
    let step = cursor.as_mut().expect("closing PDF object projection").close_step(grant);
    if !matches!(step.event, Ok(NormalProjectionEvent::Closed)) || step.work != 0 { return projection(step); }
    let bytes = std::mem::size_of::<NormalProjectionCursor>();
    if bytes > grant.release_bytes { return report(Ok(GraphImportEvent::NeedsRelease { bytes }), 0); }
    *cursor = None;
    released(bytes)
}

fn report(event: Result<GraphImportEvent, XrefStreamError>, work: usize) -> GraphImportReceipt {
    GraphImportReceipt { event, work, allocated_bytes: 0, released_bytes: 0 }
}

fn more(work: usize) -> GraphImportReceipt { report(Ok(GraphImportEvent::More), work) }
fn failed(reason: &'static str) -> GraphImportReceipt { report(Err(XrefStreamError::Structure(reason)), 1) }
fn released(bytes: usize) -> GraphImportReceipt { GraphImportReceipt { released_bytes: bytes, ..more(1) } }

fn release_paged(bytes: &mut PdfStreamBytes, grant: CosGrant) -> GraphImportReceipt {
    match bytes.cold_retire_page(grant.release_bytes) {
        Err(error) => report(Err(XrefStreamError::Decode(error)), 1),
        Ok(step) => match step.needs_release {
            Some(bytes) => report(Ok(GraphImportEvent::NeedsRelease { bytes }), 0),
            None => GraphImportReceipt { released_bytes: step.released_bytes, ..more(step.work.max(1)) },
        },
    }
}

fn stream_decode_grant(grant: CosGrant) -> StreamDataGrant {
    StreamDataGrant { work: grant.work, allocation_bytes: grant.allocation_bytes, release_bytes: grant.release_bytes }
}

fn stream_decode_receipt(step: StreamDataReceipt) -> GraphImportReceipt {
    let event = step.status.map_err(XrefStreamError::Decode).map(|status| match status {
        StreamDataStatus::NeedsAllocation { bytes } => GraphImportEvent::NeedsAllocation { bytes },
        StreamDataStatus::NeedsRelease { bytes } => GraphImportEvent::NeedsRelease { bytes },
        _ => GraphImportEvent::More,
    });
    GraphImportReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
}

fn release<T>(source: &mut Vec<T>, grant: CosGrant) -> GraphImportReceipt {
    let bytes = source.capacity() * std::mem::size_of::<T>();
    if bytes > grant.release_bytes { return report(Ok(GraphImportEvent::NeedsRelease { bytes }), 0); }
    *source = Vec::new();
    released(bytes)
}

macro_rules! receipt_from {
    ($name:ident, $input:ty, $kind:ident, $event:ident, $error:expr $(, $pattern:pat => $result:expr)?) => {
        fn $name(step: $input) -> GraphImportReceipt {
            let event = step.$event.map_err($error).map(|status| match status {
                $kind::NeedsAllocation { bytes } => GraphImportEvent::NeedsAllocation { bytes },
                $kind::NeedsRelease { bytes } => GraphImportEvent::NeedsRelease { bytes },
                $($pattern => $result,)?
                _ => GraphImportEvent::More,
            });
            GraphImportReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
        }
    };
}

receipt_from!(cos, CosReceipt, CosStatus, status, XrefStreamError::Structure);
receipt_from!(projection, crate::standards::v1_7::subsets::base::modules::xref::NormalProjectionReceipt, NormalProjectionEvent, event, |error| error);
receipt_from!(order, crate::standards::v1_7::subsets::base::modules::xref::XrefFileOrderReceipt, XrefFileOrderEvent, event, XrefStreamError::Structure);
receipt_from!(object_stream, crate::standards::v1_7::subsets::base::modules::xref::ObjectStreamReceipt, ObjectStreamEvent, event, XrefStreamError::Structure);
receipt_from!(materialization, crate::standards::v1_7::subsets::base::modules::xref::GraphMaterializationReceipt, GraphMaterializationEvent, event, XrefStreamError::Structure, GraphMaterializationEvent::Ready => GraphImportEvent::Object);

pub(crate) fn admit_box<T>(value: T) -> Option<Box<T>> {
    if std::mem::size_of::<T>() == 0 { return Some(Box::new(value)); }
    let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(std::alloc::Layout::new::<T>()) }.cast::<T>())?;
    unsafe { pointer.as_ptr().write(value); Some(Box::from_raw(pointer.as_ptr())) }
}


/// ♻️ Separates a file that needs the desktop reference reader from a rejected structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfByteGraphEvent {
    More, Object, NeedsAllocation { bytes: usize }, NeedsRelease { bytes: usize },
    ReferenceRequired, SecretRejected, NotPdf, Complete, Cancelled, Closed,
}

pub struct PdfByteGraphReceipt {
    pub event: Result<PdfByteGraphEvent, XrefStreamError>,
    pub work: usize,
    pub allocated_bytes: usize,
    pub released_bytes: usize,
}

pub struct PdfByteGraph {
    pub header: PdfHeader,
    pub origin: usize,
    pub trailer: StructuredTrailer,
    pub graph: ImportedGraph,
    pub encryption: Option<PdfEncryption>,
}

enum BytePhase { Structure, CloseStructure, Authenticate, AllocateProjection, Project, CloseIndex, Reference, NotPdf, Complete, Closing, Closed }

/// 🧩️ Composes bounded file structure and graph work while borrowing original unencrypted PDF bytes.
pub struct PdfByteGraphCursor {
    phase: BytePhase,
    structure: PdfFileStructureCursor,
    file: Option<PdfFileStructure>,
    projection: Option<Box<GraphImportCursor>>,
    security: Option<GraphSecurity>,
    encryption: Option<PdfEncryption>,
    closing_trailer: Option<XrefTrailerCursor>,
    maximum_objects: usize,
    maximum_stream_bytes: usize,
}

impl PdfByteGraphCursor {
    pub fn new(maximum_objects: usize, maximum_stream_bytes: usize) -> Self {
        Self {
            phase: BytePhase::Structure, structure: PdfFileStructureCursor::new(maximum_stream_bytes),
            file: None, projection: None, security: None, encryption: None, closing_trailer: None, maximum_objects, maximum_stream_bytes,
        }
    }

    /// 🧭 Names the byte-graph phase and, while projecting, the object phase that last ran.
    pub fn trace(&self) -> String {
        let phase = match self.phase {
            BytePhase::Structure => "structure",
            BytePhase::CloseStructure => "close-structure",
            BytePhase::Authenticate => "authenticate",
            BytePhase::AllocateProjection => "allocate-projection",
            BytePhase::Project => "project",
            BytePhase::CloseIndex => "close-index",
            BytePhase::Reference => "reference",
            BytePhase::NotPdf => "not-pdf",
            BytePhase::Complete => "complete",
            BytePhase::Closing => "closing",
            BytePhase::Closed => "closed",
        };
        let object = self.projection.as_ref().map(|cursor| {
            let name = match cursor.phase {
                Phase::Reserve => "reserve",
                Phase::Order => "order",
                Phase::Schedule(_) => "schedule",
                Phase::Normal => "normal",
                Phase::TakeNormal => "take-normal",
                Phase::CloseNormal => "close-normal",
                Phase::RawStream => "raw-stream",
                Phase::DecodeObjectStream => "decode-authenticated-object-stream",
                Phase::StreamHeader => "stream-header",
                Phase::Member => "member",
                Phase::Publish => "publish",
                Phase::CloseOrder => "close-order",
                Phase::Complete => "complete",
                Phase::Closing => "closing",
                Phase::Closed => "closed",
            };
            match cursor.phase {
                Phase::Normal => {
                    let stage = cursor.normal.as_ref().map(|stream| stream.trace()).unwrap_or("absent");
                    format!("normal/{stage}/{}", cursor.current.num)
                }
                _ => format!("{name}/{}", cursor.current.num),
            }
        });
        match object {
            Some(object) if matches!(self.phase, BytePhase::Project) => format!("{phase}/{object}"),
            _ => phase.to_string(),
        }
    }

    pub fn advance(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant, cancelled: bool) -> PdfByteGraphReceipt {
        self.advance_with_secret(source, grant, cancelled, None)
    }

    fn advance_with_secret(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant, cancelled: bool, password: Option<&str>) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        if cancelled { self.begin_close(); }
        match self.phase {
            BytePhase::Closing => report_bytes(Ok(Event::Cancelled), 0),
            BytePhase::Closed => report_bytes(Ok(Event::Closed), 0),
            BytePhase::Reference => report_bytes(Ok(Event::ReferenceRequired), 0),
            BytePhase::NotPdf => report_bytes(Ok(Event::NotPdf), 0),
            BytePhase::Complete => report_bytes(Ok(Event::Complete), 0),
            _ if grant.work == 0 => report_bytes(Ok(Event::More), 0),
            BytePhase::Structure => {
                let step = self.structure.advance(source, grant, false);
                match step.event {
                    Ok(PdfFileStructureEvent::Complete) => {
                        let Some(file) = self.structure.take() else { return byte_error("PDF structure could not transfer"); };
                        let needs_reference = !file.intact || password.is_none() && file.trailer.get_inheritable("Encrypt").is_some();
                        self.structure.begin_close();
                        self.phase = if needs_reference { BytePhase::Reference } else { BytePhase::CloseStructure };
                        self.file = Some(file);
                    }
                    Ok(PdfFileStructureEvent::RecoveryRequired) => self.phase = BytePhase::Reference,
                    Ok(PdfFileStructureEvent::NotPdf) => self.phase = BytePhase::NotPdf,
                    _ => {}
                }
                structure_receipt(step)
            }
            BytePhase::CloseStructure => {
                let step = self.structure.close_step(grant);
                if matches!(step.event, Ok(PdfFileStructureEvent::Closed)) {
                    self.phase = if self.file.as_ref().expect("PDF structure").trailer.get_inheritable("Encrypt").is_some() {
                        BytePhase::Authenticate
                    } else { BytePhase::AllocateProjection };
                }
                structure_receipt(step)
            }
            BytePhase::Authenticate => {
                let bytes = GraphSecurity::AUTHENTICATION_FRAME;
                if bytes > grant.allocation_bytes { return report_bytes(Ok(Event::NeedsAllocation { bytes }), 0); }
                let file = self.file.as_ref().expect("protected PDF structure");
                match GraphSecurity::authenticate(file, source, password.expect("protected PDF password input")) {
                    Ok((security, parameters)) => {
                        let allocated_bytes = security.key_bytes() + parameters.user_password.capacity();
                        self.security = Some(security);
                        self.encryption = Some(parameters);
                        self.phase = BytePhase::AllocateProjection;
                        PdfByteGraphReceipt { allocated_bytes, ..report_bytes(Ok(Event::More), 1) }
                    }
                    Err(AuthError::Password) => report_bytes(Ok(Event::SecretRejected), 1),
                    Err(AuthError::Structure) => byte_error("PDF standard security dictionary is unsupported or malformed"),
                }
            }
            BytePhase::AllocateProjection => {
                let file = self.file.as_ref().expect("admitted PDF byte graph source");
                if file.index.len() > self.maximum_objects { return byte_error("PDF cross-reference exceeds the admitted item count"); }
                let bytes = Self::projection_bytes();
                if bytes > grant.allocation_bytes { return report_bytes(Ok(Event::NeedsAllocation { bytes }), 0); }
                let Some(mut cursor) = admit_box(GraphImportCursor::new(file.index.len(), self.maximum_stream_bytes)) else {
                    return byte_error("unable to allocate the PDF graph projection");
                };
                cursor.security = self.security.take();
                self.projection = Some(cursor);
                self.phase = BytePhase::Project;
                PdfByteGraphReceipt { allocated_bytes: bytes, ..report_bytes(Ok(Event::More), 1) }
            }
            BytePhase::Project => {
                let file = self.file.as_ref().expect("original PDF graph source");
                let Some(bytes) = source.byte_len().checked_sub(file.origin).and_then(|length| ByteReadRange::new(source, file.origin, length)) else { return byte_error("PDF source origin has changed"); };
                let step = self.projection.as_mut().expect("retained PDF graph projection").advance(&bytes, &file.index, grant, false);
                if matches!(step.event, Ok(GraphImportEvent::Complete)) {
                    self.file.as_mut().expect("original cross-reference source").index.begin_close();
                    self.phase = BytePhase::CloseIndex;
                }
                graph_receipt(step)
            }
            BytePhase::CloseIndex => {
                let step = self.file.as_mut().expect("PDF source index retirement").index.close_step(grant);
                if step.status == Ok(XrefIndexStatus::Closed) { self.phase = BytePhase::Complete; }
                index_receipt(step)
            }
        }
    }

    /// 📭️ Quotes the allocation released when the completed graph is transferred.
    pub const fn projection_bytes() -> usize { std::mem::size_of::<GraphImportCursor>() }

    /// 📤️ Transfers original objects and trailer with a separate grant for releasing the empty projection box.
    pub fn take(&mut self, grant: CosGrant) -> Option<(PdfByteGraph, usize)> {
        let bytes = Self::projection_bytes();
        if !matches!(self.phase, BytePhase::Complete) || grant.work == 0 || bytes > grant.release_bytes { return None; }
        let graph = self.projection.as_mut()?.take()?;
        self.projection = None;
        let file = self.file.take().expect("completed PDF byte graph retains its header and trailer");
        self.phase = BytePhase::Closed;
        Some((PdfByteGraph { header: file.header, origin: file.origin, trailer: file.trailer, graph, encryption: self.encryption.take() }, bytes))
    }

    pub fn begin_close(&mut self) {
        if matches!(self.phase, BytePhase::Closing | BytePhase::Closed) { return; }
        self.structure.begin_close();
        if let Some(file) = self.file.as_mut() { file.index.begin_close(); }
        if let Some(graph) = self.projection.as_mut() { graph.begin_close(); }
        self.phase = BytePhase::Closing;
    }

    pub fn close_step(&mut self, grant: CosGrant) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        if matches!(self.phase, BytePhase::Closed) { return report_bytes(Ok(Event::Closed), 0); }
        if !matches!(self.phase, BytePhase::Closing) || grant.work == 0 { return report_bytes(Ok(Event::More), 0); }
        if self.security.is_some() || self.encryption.is_some() {
            let bytes = self.security.as_ref().map_or(0, GraphSecurity::key_bytes)
                + self.encryption.as_ref().map_or(0, |security| security.user_password.capacity());
            if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
            self.security = None;
            self.encryption = None;
            return PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) };
        }
        if let Some(projection) = self.projection.as_mut() {
            let step = projection.close_step(grant);
            if !matches!(step.event, Ok(GraphImportEvent::Closed)) || step.work != 0 { return graph_receipt(step); }
            let bytes = Self::projection_bytes();
            if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
            self.projection = None;
            return PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) };
        }
        if let Some(file) = self.file.as_mut() {
            let step = file.index.close_step(grant);
            if step.status != Ok(XrefIndexStatus::Closed) || step.work != 0 { return index_receipt(step); }
            let file = self.file.take().expect("PDF file owns its transferred trailer");
            self.closing_trailer = Some(file.trailer.into_retirement());
            return report_bytes(Ok(Event::More), 1);
        }
        if let Some(trailer) = self.closing_trailer.as_mut() {
            let step = trailer.advance(grant);
            if step.status == Ok(CosStatus::Closed) { self.closing_trailer = None; }
            let step = cos(step);
            return graph_receipt(step);
        }
        let step = self.structure.close_step(grant);
        if matches!(step.event, Ok(PdfFileStructureEvent::Closed)) {
            self.phase = BytePhase::Closed;
            return PdfByteGraphReceipt { event: Ok(Event::Closed), ..structure_receipt(step) };
        }
        structure_receipt(step)
    }
}

fn report_bytes(event: Result<PdfByteGraphEvent, XrefStreamError>, work: usize) -> PdfByteGraphReceipt {
    PdfByteGraphReceipt { event, work, allocated_bytes: 0, released_bytes: 0 }
}

fn byte_error(reason: &'static str) -> PdfByteGraphReceipt { report_bytes(Err(XrefStreamError::Structure(reason)), 1) }

fn graph_receipt(step: GraphImportReceipt) -> PdfByteGraphReceipt {
    use PdfByteGraphEvent as Event;
    let event = step.event.map(|status| match status {
        GraphImportEvent::NeedsAllocation { bytes } => Event::NeedsAllocation { bytes },
        GraphImportEvent::NeedsRelease { bytes } => Event::NeedsRelease { bytes },
        GraphImportEvent::Object => Event::Object,
        _ => Event::More,
    });
    PdfByteGraphReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
}

fn structure_receipt(step: PdfFileStructureReceipt) -> PdfByteGraphReceipt {
    use PdfByteGraphEvent as Event;
    let event = step.event.map(|status| match status {
        PdfFileStructureEvent::NeedsAllocation { bytes } => Event::NeedsAllocation { bytes },
        PdfFileStructureEvent::NeedsRelease { bytes } => Event::NeedsRelease { bytes },
        _ => Event::More,
    });
    PdfByteGraphReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
}

fn index_receipt(step: XrefIndexReceipt) -> PdfByteGraphReceipt {
    let event = step.status.map_err(XrefStreamError::Structure).map(|status| match status {
        XrefIndexStatus::NeedsRelease { bytes } => PdfByteGraphEvent::NeedsRelease { bytes },
        _ => PdfByteGraphEvent::More,
    });
    PdfByteGraphReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
}


pub struct PreparedPdfFile {
    pub header: PdfHeader,
    pub graph: ImportedGraph,
    pub trailer: Vec<PdfDictEntry>,
    pub encryption: Option<PdfEncryption>,
}

enum PreparePhase { Allocate, Bytes, TakeBytes, ReleaseBytes, Trailer, TakeTrailer, AppendInherited, Text, Interpret, Ready, Closing, Closed }

/// 🧾️ Prepares the authored graph and its native metadata without borrowing it across turns.
pub struct PdfFilePreparationCursor {
    phase: PreparePhase,
    bytes: Option<Box<PdfByteGraphCursor>>,
    header: Option<PdfHeader>,
    encryption: Option<PdfEncryption>,
    graph: Option<ImportedGraph>,
    graph_retirement: ImportedGraphRetirement,
    dictionary: Option<PdfStreamDictionaryCursor>,
    inherited: [Option<PdfDictEntry>; 4],
    trailer: Vec<PdfDictEntry>,
    trailer_replacement: Vec<PdfDictEntry>,
    trailer_reverse: usize,
    trailer_entry_retirement: Option<PdfCosCursor>,
    text: Option<RetainedTextCursor>,
    interpret: Option<InterpretedStreamCursor>,
    maximum_objects: usize,
    maximum_stream_bytes: usize,
}

impl PdfFilePreparationCursor {
    pub fn new(maximum_objects: usize, maximum_stream_bytes: usize) -> Self {
        Self {
            phase: PreparePhase::Allocate, bytes: None, header: None, encryption: None, graph: None, graph_retirement: Default::default(),
            dictionary: None, inherited: std::array::from_fn(|_| None), trailer: Vec::new(),
            trailer_replacement: Vec::new(), trailer_reverse: 0, trailer_entry_retirement: None, text: None, interpret: None, maximum_objects, maximum_stream_bytes,
        }
    }

    /// 🧭️ Names the preparation phase without allocating diagnostic text.
    pub fn stage_name(&self) -> &'static str {
        match self.phase {
            PreparePhase::Allocate => "allocate",
            PreparePhase::Bytes => "bytes",
            PreparePhase::TakeBytes => "take-bytes",
            PreparePhase::ReleaseBytes => "release-bytes",
            PreparePhase::Trailer => "trailer",
            PreparePhase::TakeTrailer => "take-trailer",
            PreparePhase::AppendInherited => "append-inherited",
            PreparePhase::Text => "text",
            PreparePhase::Interpret => "interpret",
            PreparePhase::Ready => "ready",
            PreparePhase::Closing => "closing",
            PreparePhase::Closed => "closed",
        }
    }

    /// 🧭 Names the preparation phase and the nested byte-graph phase.
    pub fn trace(&self) -> String {
        let phase = self.stage_name();
        match (self.interpret.as_ref().filter(|_| matches!(self.phase, PreparePhase::Interpret)), self.bytes.as_ref()) {
            (Some(walk), _) => format!("{phase}/{}", walk.trace()),
            (None, Some(bytes)) => format!("{phase}/{}", bytes.trace()),
            _ => phase.to_string(),
        }
    }

    pub fn advance(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant, cancelled: bool) -> PdfByteGraphReceipt {
        self.advance_with_password(source, grant, cancelled, None)
    }

    pub fn advance_with_password(&mut self, source: &(impl ByteReadSource + ?Sized), grant: CosGrant, cancelled: bool, password: Option<&str>) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        if cancelled { self.begin_close(); }
        match self.phase {
            PreparePhase::Ready => return report_bytes(Ok(Event::Complete), 0),
            PreparePhase::Closing => return report_bytes(Ok(Event::Cancelled), 0),
            PreparePhase::Closed => return report_bytes(Ok(Event::Closed), 0),
            _ if grant.work == 0 => return report_bytes(Ok(Event::More), 0),
            _ => {}
        }
        match self.phase {
            PreparePhase::Allocate => {
                let bytes = std::mem::size_of::<PdfByteGraphCursor>();
                if bytes > grant.allocation_bytes { return report_bytes(Ok(Event::NeedsAllocation { bytes }), 0); }
                let Some(cursor) = admit_box(PdfByteGraphCursor::new(self.maximum_objects, self.maximum_stream_bytes)) else {
                    return byte_error("unable to allocate the PDF file structure cursor");
                };
                self.bytes = Some(cursor);
                self.phase = PreparePhase::Bytes;
                PdfByteGraphReceipt { allocated_bytes: bytes, ..report_bytes(Ok(Event::More), 1) }
            }
            PreparePhase::Bytes => {
                let mut step = self.bytes.as_mut().expect("stable PDF source cursor").advance_with_secret(source, grant, false, password);
                if matches!(step.event, Ok(Event::Complete)) {
                    self.phase = PreparePhase::TakeBytes;
                    step.event = Ok(Event::More);
                }
                step
            }
            PreparePhase::TakeBytes => self.take_bytes(grant),
            PreparePhase::ReleaseBytes => {
                let bytes = std::mem::size_of::<PdfByteGraphCursor>();
                if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
                self.bytes = None;
                self.phase = PreparePhase::Trailer;
                PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) }
            }
            PreparePhase::Trailer => {
                let step = self.dictionary.as_mut().expect("authored PDF trailer custody").advance(grant, false);
                if matches!(step.status, Ok(CosStatus::Complete { .. })) { self.phase = PreparePhase::TakeTrailer; }
                graph_receipt(cos(step))
            }
            PreparePhase::TakeTrailer => {
                self.trailer = self.dictionary.as_mut().expect("settled PDF trailer custody").take_dictionary().expect("completed trailer");
                self.dictionary = None;
                self.phase = PreparePhase::AppendInherited;
                report_bytes(Ok(Event::More), 1)
            }
            PreparePhase::AppendInherited => self.append_inherited(grant),
            PreparePhase::Text => {
                let graph = self.graph.as_mut().expect("attached PDF graph");
                let step = self.text.as_mut().expect("native PDF text admission").advance(
                    &mut graph.objects, &mut self.trailer, |id| exact_position(&graph.positions, id), text_grant(grant), false,
                );
                if step.status == Ok(RetainedTextStatus::Complete) {
                    self.text = None;
                    self.interpret = Some(InterpretedStreamCursor::new(self.maximum_stream_bytes));
                    self.phase = PreparePhase::Interpret;
                }
                text_receipt(step)
            }
            PreparePhase::Interpret => {
                let cursor = self.interpret.as_mut().expect("interpreted PDF stream walk");
                if cursor.closing() {
                    let step = cursor.close_step(grant);
                    if step.status == Ok(CosStatus::Closed) { self.interpret = None; self.phase = PreparePhase::Ready; }
                    return graph_receipt(cos(step));
                }
                let ImportedGraph { objects, positions } = self.graph.as_mut().expect("attached PDF graph");
                let step = cursor.advance(objects, &self.trailer, |id| exact_position(positions, id), grant);
                if matches!(step.status, Ok(CosStatus::Complete { .. })) { cursor.begin_close(); }
                graph_receipt(cos(step))
            }
            _ => unreachable!(),
        }
    }

    /// 🏃️ Bytes the next unit writes when it belongs to the structure or text pass: one for a scanned byte or value, more for a unit that fills an index slot or queues a role; `None` for every other unit.
    pub fn run_write_bytes(&self) -> Option<usize> {
        match self.phase {
            PreparePhase::Bytes => self.bytes.as_ref().filter(|file| matches!(file.phase, BytePhase::Structure))?.structure.run_write_bytes(),
            PreparePhase::Text => self.text.as_ref()?.run_write_bytes(),
            _ => None,
        }
    }

    /// ✍️ Bytes the next single unit writes when it fills a slot or queue entry rather than scanning, so one unit is charged exactly that many bytes of copy.
    pub fn writing_bytes(&self) -> Option<usize> { self.run_write_bytes().filter(|&bytes| bytes > 1) }

    /// 📄️ Whether the next units only decode stream body bytes into their retained output, lex an object's own bytes, scan the cross-reference structure or retained values, move an encoded body into its retained pages, or decode an interpreted stream in place, which a bulk work grant may cover with two bytes of copy per byte unit.
    pub fn decoding_body_bytes(&self) -> bool {
        let interpreting = matches!(self.phase, PreparePhase::Interpret) && self.interpret.as_ref().is_some_and(InterpretedStreamCursor::decodes_body_bytes);
        interpreting || self.run_write_bytes() == Some(1) || matches!(self.phase, PreparePhase::Bytes) && self.bytes.as_ref().is_some_and(|file|
            matches!(file.phase, BytePhase::Project) && file.projection.as_ref().is_some_and(|graph|
                graph.retiring.is_none() && graph.length.is_none() && graph.length_reference.is_none() && graph.compressed_length.is_none()
                    && (matches!(graph.phase, Phase::Normal) && graph.normal.as_ref().is_some_and(|stream| stream.decodes_body_bytes() || stream.frames_bytes())
                        || matches!(graph.phase, Phase::RawStream) && graph.raw.as_ref().is_some_and(RawStream::copies_body_bytes)
                        || matches!(graph.phase, Phase::DecodeObjectStream) && graph.encrypted_stream.as_ref()
                            .and_then(|stream| stream.decoder.as_ref()).is_some_and(PdfDecodedStreamCursor::decodes_body_bytes))))
    }

    /// 🧵️ Quotes the next unit when it reserves empty retained slots or a fresh Flate history.
    pub fn reserving_empty_backing(&self) -> bool {
        matches!(self.phase, PreparePhase::Interpret) && self.interpret.as_ref().is_some_and(InterpretedStreamCursor::next_reserves_history)
            || matches!(self.phase, PreparePhase::Bytes) && self.bytes.as_ref().is_some_and(|file|
            matches!(file.phase, BytePhase::Project) && file.projection.as_ref().is_some_and(|graph|
                matches!(graph.phase, Phase::Reserve) || matches!(graph.phase, Phase::DecodeObjectStream) && graph.encrypted_stream.as_ref()
                    .and_then(|stream| stream.decoder.as_ref()).is_some_and(PdfDecodedStreamCursor::next_reserves_history)
                || matches!(graph.phase, Phase::Normal)
                    && graph.retiring.is_none() && graph.length.is_none() && graph.length_reference.is_none() && graph.compressed_length.is_none()
                    && graph.normal.as_ref().is_some_and(|stream| stream.next_reserves_history())))
    }

    fn take_bytes(&mut self, grant: CosGrant) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        let bytes = PdfByteGraphCursor::projection_bytes();
        if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
        let (file, _) = self.bytes.as_mut().expect("complete PDF bytes cursor").take(grant).expect("complete PDF byte graph");
        self.header = Some(file.header);
        self.encryption = file.encryption;
        self.graph = Some(file.graph);
        let (trailer, inherited) = file.trailer.into_parts();
        self.inherited = inherited;
        self.dictionary = Some(PdfStreamDictionaryCursor::with_retention(trailer, retain_trailer_entry));
        self.phase = PreparePhase::ReleaseBytes;
        PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) }
    }

    fn append_inherited(&mut self, grant: CosGrant) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        if let Some(cursor) = self.trailer_entry_retirement.as_mut() {
            let step = cursor.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.trailer_entry_retirement = None; }
            return graph_receipt(cos(step));
        }
        if let Some(entry) = self.inherited.iter_mut().find(|entry| entry.as_ref().is_some_and(|entry| entry.key == "Encrypt")) {
            self.trailer_entry_retirement = entry.take().map(PdfCosCursor::retire_dictionary_entry);
            return report_bytes(Ok(Event::More), 1);
        }
        if self.trailer_replacement.capacity() != 0 {
            if let Some(entry) = self.trailer.pop() {
                self.trailer_replacement.push(entry);
                return report_bytes(Ok(Event::More), 1);
            }
            if self.trailer.capacity() != 0 { return graph_receipt(release(&mut self.trailer, grant)); }
            let len = self.trailer_replacement.len();
            if self.trailer_reverse < len / 2 {
                self.trailer_replacement.swap(self.trailer_reverse, len - 1 - self.trailer_reverse);
                self.trailer_reverse += 1;
                return report_bytes(Ok(Event::More), 1);
            }
            self.trailer = std::mem::take(&mut self.trailer_replacement);
            return report_bytes(Ok(Event::More), 1);
        }
        let needed = self.trailer.len() + self.inherited.iter().flatten().count();
        if self.trailer.capacity() < needed {
            let bytes = needed * std::mem::size_of::<PdfDictEntry>();
            if bytes > grant.allocation_bytes { return report_bytes(Ok(Event::NeedsAllocation { bytes }), 0); }
            if self.trailer_replacement.try_reserve_exact(needed).is_err() { return byte_error("unable to allocate the merged PDF trailer"); }
            return PdfByteGraphReceipt { allocated_bytes: self.trailer_replacement.capacity() * std::mem::size_of::<PdfDictEntry>(), ..report_bytes(Ok(Event::More), 1) };
        }
        if let Some(entry) = self.inherited.iter_mut().find_map(Option::take) {
            self.trailer.push(entry);
            return report_bytes(Ok(Event::More), 1);
        }
        self.text = Some(RetainedTextCursor::new(self.graph.as_ref().expect("prepared PDF graph").objects.len()));
        self.phase = PreparePhase::Text;
        report_bytes(Ok(Event::More), 1)
    }

    /// 📤️ Moves the original graph and prepared metadata to semantic lifting without a clone.
    pub fn take(&mut self) -> Option<PreparedPdfFile> {
        if !matches!(self.phase, PreparePhase::Ready) { return None; }
        let file = PreparedPdfFile {
            header: self.header.take()?, graph: self.graph.take()?, trailer: std::mem::take(&mut self.trailer), encryption: self.encryption.take(),
        };
        self.phase = PreparePhase::Closed;
        Some(file)
    }

    pub fn begin_close(&mut self) {
        if matches!(self.phase, PreparePhase::Closing | PreparePhase::Closed) { return; }
        if let Some(bytes) = self.bytes.as_mut() { bytes.begin_close(); }
        if let Some(text) = self.text.as_mut() { text.begin_close(); }
        if let Some(interpret) = self.interpret.as_mut() { interpret.begin_close(); }
        self.phase = PreparePhase::Closing;
    }

    pub fn close_step(&mut self, grant: CosGrant) -> PdfByteGraphReceipt {
        use PdfByteGraphEvent as Event;
        if matches!(self.phase, PreparePhase::Closed) { return report_bytes(Ok(Event::Closed), 0); }
        if !matches!(self.phase, PreparePhase::Closing) || grant.work == 0 { return report_bytes(Ok(Event::More), 0); }
        if let Some(encryption) = self.encryption.as_ref() {
            let bytes = encryption.user_password.capacity();
            if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
            self.encryption = None;
            return PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) };
        }
        if let Some(cursor) = self.bytes.as_mut() {
            let mut step = cursor.close_step(grant);
            if !matches!(step.event, Ok(Event::Closed)) || step.work != 0 {
                if matches!(step.event, Ok(Event::Closed)) { step.event = Ok(Event::More); }
                return step;
            }
            let bytes = std::mem::size_of::<PdfByteGraphCursor>();
            if bytes > grant.release_bytes { return report_bytes(Ok(Event::NeedsRelease { bytes }), 0); }
            self.bytes = None;
            return PdfByteGraphReceipt { released_bytes: bytes, ..report_bytes(Ok(Event::More), 1) };
        }
        if let Some(cursor) = self.text.as_mut() {
            let step = cursor.close_step(text_grant(grant));
            if step.status == Ok(RetainedTextStatus::Closed) { self.text = None; }
            return text_receipt(step);
        }
        if let Some(cursor) = self.interpret.as_mut() {
            let step = cursor.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.interpret = None; }
            return graph_receipt(cos(step));
        }
        if let Some(cursor) = self.trailer_entry_retirement.as_mut() {
            let step = cursor.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.trailer_entry_retirement = None; }
            return graph_receipt(cos(step));
        }
        if let Some(entry) = self.inherited.iter_mut().find_map(Option::take) {
            self.trailer_entry_retirement = Some(PdfCosCursor::retire_dictionary_entry(entry));
            return report_bytes(Ok(Event::More), 1);
        }
        if let Some(cursor) = self.dictionary.as_mut() {
            let step = cursor.close_step(grant);
            if step.status == Ok(CosStatus::Closed) { self.dictionary = None; }
            return graph_receipt(cos(step));
        }
        for entries in [&mut self.trailer, &mut self.trailer_replacement] {
            if entries.capacity() == 0 { continue; }
            self.dictionary = Some(PdfStreamDictionaryCursor::with_retention(std::mem::take(entries), retain_trailer_entry));
            return report_bytes(Ok(Event::More), 1);
        }
        if let Some(graph) = self.graph.as_mut() {
            let step = self.graph_retirement.close_step(graph, grant);
            if matches!(step.event, Ok(GraphImportEvent::Closed)) { self.graph = None; }
            return graph_receipt(step);
        }
        self.phase = PreparePhase::Closed;
        report_bytes(Ok(Event::Closed), 0)
    }
}

pub fn exact_position(positions: &XrefIndex, id: ObjRef) -> Option<usize> {
    match positions.get(&id.num) {
        Some(XrefEntry::Normal { offset, gen }) if *gen == id.gen => Some(*offset),
        _ => None,
    }
}

fn retain_trailer_entry(entry: &PdfDictEntry, _: bool) -> bool { !WRITER_TRAILER_KEYS.contains(&entry.key.as_str()) }

fn text_grant(grant: CosGrant) -> RetainedTextGrant {
    RetainedTextGrant { work: grant.work, allocation_bytes: grant.allocation_bytes, release_bytes: grant.release_bytes }
}

fn text_receipt(step: RetainedTextReceipt) -> PdfByteGraphReceipt {
    let event = step.status.map_err(XrefStreamError::Structure).map(|status| match status {
        RetainedTextStatus::NeedsAllocation { bytes } => PdfByteGraphEvent::NeedsAllocation { bytes },
        RetainedTextStatus::NeedsRelease { bytes } => PdfByteGraphEvent::NeedsRelease { bytes },
        _ => PdfByteGraphEvent::More,
    });
    PdfByteGraphReceipt { event, work: step.work, allocated_bytes: step.allocated_bytes, released_bytes: step.released_bytes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::v1_7::subsets::base::modules::xref::{read_file_xref, Resolver};

    const COMPRESSED: &[u8] = include_bytes!("../../../🧪️tests/🧫️fixtures/📦️object-stream/🧪️compressed.pdf");

    fn grant() -> CosGrant { CosGrant { work: 1, allocation_bytes: 16_000_000, release_bytes: 16_000_000 } }

    #[test]
    fn retained_import_matches_the_reference_graph_on_every_one_unit_turn() {
        let input = COMPRESSED;
        let (_, offset, xref) = read_file_xref(input).unwrap();
        let mut decode = GraphImportCursor::new(xref.entries.len(), 1_000_000);
        let mut retained = 0usize;
        let mut published = 0;
        let output = (0..100_000).find_map(|_| {
            let step = decode.advance(&input[offset..], &xref.entries, grant(), false);
            assert!(step.work <= 1);
            retained += step.allocated_bytes;
            retained = retained.checked_sub(step.released_bytes).unwrap();
            match step.event.unwrap() {
                GraphImportEvent::More => None,
                GraphImportEvent::Object => { published += 1; None }
                GraphImportEvent::Complete => decode.take(),
                event => panic!("unexpected graph event {event:?}"),
            }
        }).expect("one-unit retained graph completion");
        let reference = Resolver::new(&input[offset..], xref.entries).resolve_all(None).unwrap();
        assert_eq!(published, output.objects.len());
        assert_eq!(output.objects, reference.objects);
        assert!(retained > 0);
    }

    #[test]
    fn cancellation_releases_only_admitted_storage_before_reporting_closed() {
        let (_, offset, xref) = read_file_xref(COMPRESSED).unwrap();
        let mut decode = GraphImportCursor::new(xref.entries.len(), 1_000_000);
        let mut retained = 0usize;
        let mut published = 0;
        for _ in 0..100_000 {
            let step = decode.advance(&COMPRESSED[offset..], &xref.entries, grant(), false);
            retained += step.allocated_bytes;
            retained = retained.checked_sub(step.released_bytes).unwrap();
            if step.event.unwrap() == GraphImportEvent::Object { published += 1; }
            if published == 3 { break; }
        }
        assert_eq!(published, 3);
        assert_eq!(decode.advance(COMPRESSED, &xref.entries, grant(), true).event.unwrap(), GraphImportEvent::Cancelled);
        let denied = CosGrant { release_bytes: 0, ..grant() };
        assert!((0..100).any(|_| matches!(decode.close_step(denied).event, Ok(GraphImportEvent::NeedsRelease { .. }))));
        let mut closed = false;
        for _ in 0..100_000 {
            let step = decode.close_step(grant());
            assert!(step.work <= 1);
            retained = retained.checked_sub(step.released_bytes).unwrap();
            if step.event.unwrap() == GraphImportEvent::Closed { closed = true; break; }
        }
        assert!(closed);
        assert_eq!(retained, 0);
        assert!(decode.take().is_none());
    }
    #[test]
    fn byte_graph_retires_structure_and_graph_after_cancellation() {
        assert!(std::mem::size_of::<PdfByteGraphCursor>() < 32 * 1024);
        assert!(PdfByteGraphCursor::projection_bytes() < 32 * 1024);
        let mut cursor = PdfByteGraphCursor::new(100, 1_000_000);
        let grant = CosGrant { work: 1, allocation_bytes: 32 * 1024, release_bytes: 32 * 1024 };
        let mut retained = 0usize;
        let mut objects = 0;
        for _ in 0..100_000 {
            let step = cursor.advance(COMPRESSED, grant, false);
            assert!(step.work <= 1);
            retained += step.allocated_bytes;
            retained = retained.checked_sub(step.released_bytes).unwrap();
            if step.event.unwrap() == PdfByteGraphEvent::Object { objects += 1; }
            if objects == 3 { break; }
        }
        assert_eq!(objects, 3);
        assert_eq!(cursor.advance(COMPRESSED, grant, true).event.unwrap(), PdfByteGraphEvent::Cancelled);
        for _ in 0..100_000 {
            let step = cursor.close_step(grant);
            assert!(step.work <= 1);
            retained = retained.checked_sub(step.released_bytes).unwrap();
            if step.event.unwrap() == PdfByteGraphEvent::Closed { assert_eq!(retained, 0); return; }
        }
        panic!("PDF byte graph did not release all of its allocations");
    }

    #[test]
    fn prepared_pdf_transcodes_original_metadata_without_a_one_turn_owner_spike() {
        assert!(std::mem::size_of::<PdfFilePreparationCursor>() < 32 * 1024);
        let grant = CosGrant { work: 1, allocation_bytes: 32 * 1024, release_bytes: 32 * 1024 };
        for cancel_before_transfer in [false, true] {
            let mut cursor = PdfFilePreparationCursor::new(100, 1_000_000);
            let mut retained = 0usize;
            let mut complete = false;
            for _ in 0..100_000 {
                let step = cursor.advance(COMPRESSED, grant, false);
                assert!(step.work <= 1);
                retained += step.allocated_bytes;
                retained = retained.checked_sub(step.released_bytes).unwrap();
                match step.event.unwrap() {
                    PdfByteGraphEvent::Complete => { complete = true; break; }
                    PdfByteGraphEvent::Object | PdfByteGraphEvent::More => {}
                    event => panic!("unexpected bounded PDF preparation status {event:?}"),
                }
            }
            assert!(complete);
            if cancel_before_transfer {
                cursor.begin_close();
                for _ in 0..100_000 {
                    let step = cursor.close_step(grant);
                    retained = retained.checked_sub(step.released_bytes).unwrap();
                    if step.event.unwrap() == PdfByteGraphEvent::Closed { break; }
                }
                assert_eq!(retained, 0);
                assert!(cursor.take().is_none());
            } else {
                let file = cursor.take().unwrap();
                let info = file.graph.objects.iter().find(|object| object.id == ObjRef { num: 6, gen: 0 }).unwrap();
                assert_eq!(info.value.dict_get("Title"), Some(&PdfObject::Text("Compressed".into())));
                assert!(!file.trailer.iter().any(|entry| WRITER_TRAILER_KEYS.contains(&entry.key.as_str())));
            }
        }
    }

    #[test]
    fn prepared_incremental_pdf_inherits_root_and_info_and_releases_each_trailer() {
        use std::io::Write;
        let prior = COMPRESSED.windows(9).rposition(|window| window == b"startxref").unwrap();
        let previous_offset = std::str::from_utf8(&COMPRESSED[prior + 9..]).unwrap().split_whitespace().next().unwrap();
        let mut data = COMPRESSED.to_vec();
        let object = data.len() + 1;
        write!(data, "\n50 0 obj\n155\nendobj\n").unwrap();
        let xref = data.len();
        write!(data, "xref\n50 1\n{object:010} 00000 n \ntrailer\n<< /Size 51 /Prev {previous_offset} >>\nstartxref\n{xref}\n%%EOF\n").unwrap();
        let (_, _, original) = read_file_xref(&data).unwrap();
        assert!(!original.brute_forced);
        for cancel in [false, true] {
            let mut cursor = PdfFilePreparationCursor::new(100, 1_000_000);
            let grant = CosGrant { work: 1, allocation_bytes: 32 * 1024, release_bytes: 32 * 1024 };
            let mut retained = 0usize;
            for _ in 0..100_000 {
                let step = cursor.advance(&data, grant, false);
                assert!(step.work <= 1);
                retained = (retained + step.allocated_bytes).checked_sub(step.released_bytes).unwrap();
                match step.event.unwrap() {
                    PdfByteGraphEvent::More | PdfByteGraphEvent::Object => {}
                    PdfByteGraphEvent::Complete => break,
                    event => panic!("unexpected incremental PDF preparation status {event:?}"),
                }
            }
            assert!(matches!(cursor.phase, PreparePhase::Ready));
            if cancel {
                cursor.begin_close();
                for _ in 0..100_000 {
                    let step = cursor.close_step(grant);
                    retained = retained.checked_sub(step.released_bytes).unwrap();
                    if step.event.unwrap() == PdfByteGraphEvent::Closed { break; }
                }
                assert!(matches!(cursor.phase, PreparePhase::Closed));
                assert_eq!(retained, 0);
            } else {
                let file = cursor.take().unwrap();
                let expected: Vec<_> = original.trailer.iter().filter(|entry| retain_trailer_entry(entry, false)).cloned().collect();
                assert_eq!(file.trailer, expected);
                assert!(file.graph.objects.iter().any(|object| object.id.num == 50 && object.value == PdfObject::Int(155)));
            }
        }
    }

    #[test]
    fn inherited_trailer_backing_can_grow_with_one_work_unit() {
        let mut cursor = PdfFilePreparationCursor::new(0, 0);
        let ordered = ["CustomFirst", "CustomSecond", "CustomThird", "Root", "Info"];
        cursor.trailer = Vec::from(ordered[..3].iter().map(|key| PdfDictEntry::new(*key, PdfObject::Null)).collect::<Vec<_>>().into_boxed_slice());
        cursor.inherited[0] = Some(PdfDictEntry::new("Root", PdfObject::Ref(ObjRef { num: 1, gen: 0 })));
        cursor.inherited[1] = Some(PdfDictEntry::new("Info", PdfObject::Ref(ObjRef { num: 6, gen: 0 })));
        cursor.graph = Some(ImportedGraph { objects: Vec::new(), positions: XrefIndex::default() });
        cursor.phase = PreparePhase::AppendInherited;
        let grant = CosGrant { work: 1, allocation_bytes: 4096, release_bytes: 4096 };
        let refused = cursor.append_inherited(CosGrant { allocation_bytes: 0, ..grant });
        assert!(matches!(refused.event, Ok(PdfByteGraphEvent::NeedsAllocation { .. })));
        let mut released = 0;
        let mut allocated = 0;
        for _ in 0..30 {
            let step = cursor.append_inherited(grant);
            assert!(matches!(step.event, Ok(PdfByteGraphEvent::More)) && step.work == 1);
            released += step.released_bytes;
            allocated += step.allocated_bytes;
            if matches!(cursor.phase, PreparePhase::Text) { break; }
        }
        assert!(matches!(cursor.phase, PreparePhase::Text));
        assert!(allocated >= ordered.len() * std::mem::size_of::<PdfDictEntry>());
        assert!(released >= 3 * std::mem::size_of::<PdfDictEntry>());
        assert!(cursor.trailer.iter().map(|entry| entry.key.as_str()).eq(ordered));
    }

    /// 🌐️ The most one browser turn can copy through a run: the interactive component's per-turn copy grant.
    const BROWSER_TURN_COPY: usize = 512 * 1024;

    /// 📂️ The bytes of a ledger document, found by walking up from the crate to the first directory that holds its path.
    fn ledger_file(relative: &str) -> Vec<u8> {
        let start = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let found = start.ancestors().map(|directory| directory.join(relative)).find(|path| path.is_file()).unwrap_or_else(|| panic!("ledger document {relative} is not under {start:?}"));
        std::fs::read(found).unwrap()
    }

    /// 🏃️ Prepares `input` with the grant each unit quotes, covering every scanning pass with `run` units per call (single units when `run` is zero); the outcome, the calls, the largest copy of one call's work and the calls the structure and text passes took.
    fn prepare_driven(input: &[u8], run: usize) -> (Result<PreparedPdfFile, String>, usize, usize, usize) {
        let mut cursor = PdfFilePreparationCursor::new(100_000, 64 << 20);
        let mut grant = CosGrant { work: 1, allocation_bytes: 0, release_bytes: 0 };
        let (mut calls, mut largest, mut passes) = (0, 0, 0);
        loop {
            let bodies = run != 0 && cursor.decoding_body_bytes();
            let writes = if bodies { None } else { cursor.writing_bytes() };
            let unit = if bodies { 2 } else { writes.map_or(128, |bytes| bytes.max(2)) };
            grant.work = if bodies || run != 0 && writes.is_some() { run } else { 1 };
            calls += 1;
            let trace = cursor.trace();
            passes += usize::from(trace.starts_with("bytes/structure") || trace == "text");
            let step = cursor.advance(input, grant, false);
            assert!(step.work <= grant.work && step.allocated_bytes <= grant.allocation_bytes && step.released_bytes <= grant.release_bytes, "a unit stays inside its grant");
            largest = largest.max(step.work * unit);
            match step.event {
                Ok(PdfByteGraphEvent::NeedsAllocation { bytes }) => grant.allocation_bytes = bytes,
                Ok(PdfByteGraphEvent::NeedsRelease { bytes }) => grant.release_bytes = bytes,
                Ok(PdfByteGraphEvent::More | PdfByteGraphEvent::Object) => { grant.allocation_bytes = 0; grant.release_bytes = 0; }
                Ok(PdfByteGraphEvent::Complete) => return (Ok(cursor.take().expect("prepared PDF file")), calls, largest, passes),
                other => return (Err(format!("{other:?}")), calls, largest, passes),
            }
        }
    }

    /// 🏃️ LAW: the xref structure pass and the retained-text pass run as body bytes: every ledger document prepares to exactly the objects, trailer and header that single units reach, no run copies more than one browser turn, and the runs take at most a quarter of the single-unit calls over the ledger.
    #[test]
    fn body_runs_prepare_every_real_world_document_like_single_units_in_fewer_calls() {
        let ledger: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🌍️real-world/🔣️.json")).unwrap();
        let mut report = Vec::new();
        for case in ledger["documents"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let input = &ledger_file(case["path"].as_str().unwrap());
            let (single, unit_calls, _, unit_passes) = prepare_driven(input, 0);
            let (run, run_calls, largest, run_passes) = prepare_driven(input, 4096);
            assert!(largest <= BROWSER_TURN_COPY, "{name}: a run copies {largest} bytes");
            match (single, run) {
                (Ok(single), Ok(run)) => assert!(
                    single.header.offset() == run.header.offset() && single.graph.objects == run.graph.objects && single.trailer == run.trailer,
                    "{name}: a body-run preparation reaches the single-unit file"
                ),
                (single, run) => assert_eq!(single.map(|_| ()), run.map(|_| ()), "{name}: a body-run preparation reaches the single-unit outcome"),
            }
            report.push((name.to_owned(), unit_calls, run_calls, unit_passes, run_passes));
        }
        let total = |select: fn(&(String, usize, usize, usize, usize)) -> (usize, usize)| report.iter().map(select).fold((0, 0), |(units, runs), (unit, run)| (units + unit, runs + run));
        let (units, runs) = total(|(_, unit, run, _, _)| (*unit, *run));
        let (pass_units, pass_runs) = total(|(_, _, _, unit, run)| (*unit, *run));
        println!("prepare runs (name, calls single, calls run, structure and text pass calls single, run): {report:?}");
        assert!(4 * runs <= units, "body runs save at least three quarters of the ledger's calls ({runs} of {units}): {report:?}");
        assert!(8 * pass_runs <= pass_units, "body runs save at least seven eighths of the structure and text pass calls ({pass_runs} of {pass_units}): {report:?}");
    }

    /// 🪙️ What one browser turn grants a decode step, and the contract's token and body-byte costs the importer charges per unit: the copy grant, the retained items, the fuel (one unit per token, one per 64 body bytes).
    /// 📏️ Bytes the interpreted-stream pass may copy per decoded stream beyond two bytes per decoded body byte: the inflate history and every output page only reserve empty backing, each as a unit of its own, and copy nothing; the walk record (about 9 KiB), the sanitized dictionary and its retirement; the inflate history and output pages only reserve empty backing and copy nothing (institution diagram: 85 KB per stream while the history reservation shared a call with decoding).
    const INTERPRET_COPY_PER_STREAM: usize = 20 << 10;
    const TURN_COPY: usize = 1_048_463;
    const TURN_ITEMS: usize = 63;
    const TURN_FUEL: usize = 4096;

    /// 🧮️ Prepares `input` under the importer's accounting (copy charged per unit, bulk runs for body bytes and slot writes, an allocation charged as copy unless it only reserves empty backing, a turn ending when its copy, item or fuel grant is spent or a demand cannot be met); the outcome, the turns, and per pass `(calls, copy, work)`.
    fn prepare_turns(input: &[u8]) -> (Result<PreparedPdfFile, String>, usize, std::collections::BTreeMap<String, (usize, usize, usize)>) {
        let mut cursor = PdfFilePreparationCursor::new(100_000, 64 << 20);
        let (mut turns, mut remaining, mut items, mut fuel, mut demanded, mut stalled) = (1, TURN_COPY, TURN_ITEMS, TURN_FUEL, 0, 0);
        let mut report = std::collections::BTreeMap::new();
        loop {
            let bodies = cursor.decoding_body_bytes();
            let writes = if bodies { None } else { cursor.writing_bytes() };
            let unit = if bodies { 2 } else { writes.map_or(128, |bytes| bytes.max(2)) };
            if remaining < unit || items == 0 || fuel == 0 { turns += 1; (remaining, items, fuel) = (TURN_COPY, TURN_ITEMS, TURN_FUEL); }
            let empty = cursor.reserving_empty_backing();
            let running = bodies || writes.is_some();
            let work = if running { (remaining.saturating_sub(demanded) / (2 * unit)).min(fuel * 64).max(1) } else { 1 };
            let boundary = if empty { TURN_COPY } else { remaining - unit * work };
            let grant = CosGrant { work, allocation_bytes: boundary.min(16 << 20), release_bytes: TURN_COPY };
            let trace = cursor.trace();
            let step = cursor.advance(input, grant, false);
            let copied = if empty { 0 } else { step.allocated_bytes } + step.work * unit;
            assert!(copied <= remaining, "{trace}: a call copies {copied} of {remaining}");
            remaining -= copied;
            fuel = fuel.saturating_sub(step.work.div_ceil(if running { 64 } else { 1 }));
            items = items.saturating_sub(usize::from(step.allocated_bytes != 0 || matches!(step.event, Ok(PdfByteGraphEvent::Object | PdfByteGraphEvent::Complete))));
            let entry = report.entry(trace.clone()).or_insert((0, 0, 0));
            *entry = (entry.0 + 1, entry.1 + copied, entry.2 + step.work);
            demanded = 0;
            match step.event {
                Ok(PdfByteGraphEvent::NeedsAllocation { bytes }) => { demanded = bytes; turns += 1; (remaining, items, fuel) = (TURN_COPY, TURN_ITEMS, TURN_FUEL); }
                Ok(PdfByteGraphEvent::NeedsRelease { .. }) => { turns += 1; (remaining, items, fuel) = (TURN_COPY, TURN_ITEMS, TURN_FUEL); }
                Ok(PdfByteGraphEvent::More | PdfByteGraphEvent::Object) => {}
                Ok(PdfByteGraphEvent::Complete) => return (Ok(cursor.take().expect("prepared PDF file")), turns, report),
                other => return (Err(format!("{other:?}")), turns, report),
            }
            stalled = if step.work == 0 { stalled + 1 } else { 0 };
            assert!(stalled < 64, "{trace}: no progress");
        }
    }

    /// 🚦️ LAW: preparation fits its share of the registered route's settlement bound (the route lets an open settle in 512 host turns plus 512 per MiB of file and prepare and lift each take at most half of it): under the browser turn's copy, item and fuel grants every real-world document prepares to the file single units reach in at most that many turns, and the interpreted-stream pass (the 1,345 forms of the institution diagram) takes at most a third of the document's turns.
    #[test]
    fn real_world_documents_prepare_within_half_of_their_route_turn_bound() {
        let ledger: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🌍️real-world/🔣️.json")).unwrap();
        let mut report = Vec::new();
        for case in ledger["documents"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let input = ledger_file(case["path"].as_str().unwrap());
            let (file, turns, passes) = prepare_turns(&input);
            let (single, ..) = prepare_driven(&input, 0);
            match (single, file) {
                (Ok(single), Ok(file)) => assert!(single.header.offset() == file.header.offset() && single.graph.objects == file.graph.objects && single.trailer == file.trailer, "{name}: the accounted preparation reaches the single-unit file"),
                (single, file) => assert_eq!(single.map(|_| ()), file.map(|_| ()), "{name}: the accounted preparation reaches the single-unit outcome"),
            }
            let bound = (512 + 512 * input.len().div_ceil(1 << 20)) / 2;
            let interpreted: usize = passes.iter().filter(|(pass, _)| pass.starts_with("interpret")).map(|(_, (_, copy, _))| copy).sum();
            report.push((name.to_owned(), turns, interpreted.div_ceil(TURN_COPY)));
            assert!(turns <= bound, "{name}: prepared in {turns} turns, above {bound}: {passes:?}");
            let streams = passes.get("interpret/swap").map_or(0, |(calls, ..)| *calls);
            let (_, decode_copy, decode_work) = passes.get("interpret/decode").copied().unwrap_or_default();
            let overhead = interpreted - (2 * decode_work).min(decode_copy);
            assert!(overhead <= INTERPRET_COPY_PER_STREAM * (streams + 1), "{name}: the interpreted-stream pass copies {overhead} bytes beyond its body bytes for {streams} streams, above {INTERPRET_COPY_PER_STREAM} each: {passes:?}");
            assert!(3 * interpreted.div_ceil(TURN_COPY) <= turns + 3, "{name}: the interpreted-stream pass copies {interpreted} bytes of the {turns} turns: {passes:?}");
        }
        println!("prepare turns (name, turns, interpreted-stream pass copy in turns): {report:?}");
    }
}
