//! ⏳️ A snapshot's binary Pack encoded in bounded steps under its declared envelope, byte-identical to `ArtifactPack::encode_pack`.

use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_framework_dsl_record::RecordValue;
use semio_framework_value::{ValueError, ValueRefusalKind};

/// 🧱️ Body bytes one work unit of the envelope copy covers: a memcpy of this size costs far less than the interpretive work of a unit.
const WRAP_BYTES_PER_UNIT: usize = 4096;

/// ⏳️ Encodes one snapshot record (the document encode runs as one step, the envelope copy in bounded runs; cancellation is honoured between steps) into its enveloped Pack across bounded steps; dropping it abandons the encode.
pub struct ResumableSnapshotPack {
    document: Option<(semio_framework_dsl_record::RecordSpec, RecordValue)>,
    symbols: u64,
    envelope_id: &'static str,
    wrapping: Option<(Vec<u8>, Vec<u8>, usize)>,
}

impl ResumableSnapshotPack {
    /// 🌱️ Starts the encode of `record`, the whole record projection of one `T`, under `T`'s authored spec and envelope.
    pub fn new<T: ArtifactPack + ArtifactDsl>(record: RecordValue) -> Result<Self, ValueError> {
        let spec = T::record_spec().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "resumable Pack requires an authored record spec"))?;
        Ok(Self { document: Some((spec, record)), symbols: 0, envelope_id: T::envelope_id(), wrapping: None })
    }

    /// 🔢️ Distinct symbols the document interns; not tracked by the single-step encode, always zero.
    pub fn symbol_count(&self) -> u64 {
        self.symbols
    }

    /// 🧮️ Advances by about `units` rows or fields while `more` allows; yields the complete enveloped bytes once, after the finished body was copied behind its envelope header in runs of `units` times [`WRAP_BYTES_PER_UNIT`] bytes.
    pub fn step(&mut self, units: usize, more: &mut dyn FnMut() -> bool) -> Result<Option<Vec<u8>>, ValueError> {
        if let Some((out, body, copied)) = self.wrapping.as_mut() {
            let end = (*copied + units.max(1) * WRAP_BYTES_PER_UNIT).min(body.len());
            out.extend_from_slice(&body[*copied..end]);
            *copied = end;
            return Ok(if end >= body.len() { self.wrapping.take().map(|(out, _, _)| out) } else { None });
        }
        if !more() { return Ok(None); }
        let Some((spec, record)) = self.document.take() else { return Ok(None) };
        let body = pack::record::encode_document(&spec, &record, &pack::record::EncodeOptions::default()).map_err(semio_os_pack::PackRefusal::into_value_error)?;
        let envelope = semio_os_semio::SemioEnvelope::from_envelope_id(self.envelope_id, semio_os_semio::Component::Pack, 1).map_err(semio_os_semio::SemioError::into_value_error)?;
        let mut out = semio_os_semio::wrap_binary(&envelope, &[]);
        out.reserve_exact(body.len());
        self.wrapping = Some((out, body, 0));
        Ok(None)
    }
}
