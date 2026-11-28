//! 🌱️ Store native ArtifactPack genesis admission capability.

use semio_framework_pack_json_retained_schema::{OwnedSchemaToken, OwnedSchemaTokenKind, OwnedSchemaDecodeDiagnostic, OwnedSchemaRecordCursor};
use crate::ArtifactEnvelopeFreshVcsAuthority;
pub struct ArtifactGenesisPackCapture {
    pub replacement: Option<semio_framework_job::ReplacementIdentity>,
    pub token: OwnedSchemaToken,
    pub relative: usize,
    pub bytes: Vec<u8>,
    pub hasher: semio_framework_hash::Hasher,
    pub complete: bool,
    pub(super) high: Option<u8>,
}

impl ArtifactGenesisPackCapture {
    pub fn admit<P>(self,snapshot:P)->semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis<P>{let digest=*self.hasher.finalize().as_bytes();semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_verified_pack(snapshot,self.bytes,digest)}
    pub fn new(token: OwnedSchemaToken, cx: &semio_framework_job::StepContext<'_>) -> Result<Self, OwnedSchemaDecodeDiagnostic> {
        let extent = token.end.saturating_sub(token.start).saturating_sub(2) as usize;
        if token.kind != OwnedSchemaTokenKind::String || extent == 0 || extent & 1 != 0 { return Err(ArtifactEnvelopeFreshVcsAuthority::<(), ()>::diagnostic("artifact-envelope.genesis-pack-hex")); }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(extent / 2).map_err(|_| ArtifactEnvelopeFreshVcsAuthority::<(), ()>::diagnostic("artifact-envelope.genesis-pack-capacity"))?;
        Ok(Self { replacement: cx.replacement_capture(), token, relative: 1, bytes, hasher: semio_framework_hash::Hasher::new(), complete: false, high: None })
    }
    pub fn step(&mut self, source: &OwnedSchemaRecordCursor, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, OwnedSchemaDecodeDiagnostic> {
        if cx.replacement_is_stale(self.replacement) || cx.is_cancelled() { return Err(ArtifactEnvelopeFreshVcsAuthority::<(), ()>::diagnostic("artifact-envelope.genesis-pack-stale")); }
        cx.set_stage("artifact-genesis-pack");
        { static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n < 4 || n % 20000 == 0 { eprintln!("[DEBUG] a2 genesis n={n} relative={} extent_end={} fuel={} fuel_exhausted={} deadline_exceeded={}", self.relative, self.token.end.saturating_sub(self.token.start), cx.fuel_remaining(), cx.fuel_exhausted(), cx.deadline_exceeded()); } }
        while !self.complete && !cx.should_yield() && cx.fuel_remaining() != 0 {
            if self.token.start + self.relative as u64 + 1 >= self.token.end { self.complete = true; break; }
            let mut pair = [0; 1];
            if source.copy_token_bytes(self.token, self.relative, &mut pair) != 1 { return Err(ArtifactEnvelopeFreshVcsAuthority::<(), ()>::diagnostic("artifact-envelope.genesis-pack-truncated")); }
            let nibble = |byte| match byte { b'0'..=b'9' => Some(byte-b'0'), b'a'..=b'f' => Some(byte-b'a'+10), _ => None };
            let Some(value) = nibble(pair[0]) else { return Err(ArtifactEnvelopeFreshVcsAuthority::<(), ()>::diagnostic("artifact-envelope.genesis-pack-hex")); };
            if let Some(high) = self.high.take() { let byte = high << 4 | value; self.bytes.push(byte); self.hasher.update(&[byte]); } else { self.high = Some(value); }
            self.relative += 1;
            cx.consume_fuel(1);
        }
        Ok(self.complete)
    }
}
