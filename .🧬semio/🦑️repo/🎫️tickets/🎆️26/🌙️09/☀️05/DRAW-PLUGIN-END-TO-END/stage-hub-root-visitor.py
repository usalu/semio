from pathlib import Path
import difflib
root=Path("🌎️hub/🗿️artifact-authority/🦀️.rs")
s=root.read_text()
needle="/// 🧪️ Trusted codec port; the authority validates both sides and applies operations one-by-one.\n"
assert s.count(needle)==1
addition="""/// 🪪️ One codec-derived immutable blob root and its authenticated logical extent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckpointBlobRoot {
    pub digest: [u8; 32],
    pub size: u64,
    pub pages: u32,
}

/// 🗺️ Receives one root at a time from the exact trusted codec output.
pub trait CheckpointBlobRootSink {
    /// 📥️ Accepts one root while retaining the caller's resource and cancellation limits.
    fn root(&mut self, root: CheckpointBlobRoot) -> Result<(), AuthorityError>;
}

"""
s=s.replace(needle,addition+needle,1)
needle="    /// ➡️ Applies exactly one already-accepted operation, transferring pair ownership on success.\n"
assert s.count(needle)==1
addition="""    /// 🗺️ Visits every external root in this exact output pair. Unimplemented codecs refuse.
    async fn visit_checkpoint_blob_roots(&self, pair: &ArtifactPair, context: &OperationContext<'_>, sink: &mut dyn CheckpointBlobRootSink) -> Result<(), AuthorityError> {
        let _ = (pair, context, sink);
        Err(AuthorityError::Codec { stage: ArtifactValidationStage::Output, message: "checkpoint blob root traversal is unavailable".into() })
    }

"""
s=s.replace(needle,addition+needle,1)
needle="/// 📜️ Check In is a replica fold of the hub's own ledger, separate from one-operation application:\n"
assert s.count(needle)==1
addition="""struct CheckpointBlobRoster<'a, 'b> {
    context: &'a OperationContext<'b>,
    roots: Vec<CheckpointBlobRoot>,
}

impl CheckpointBlobRootSink for CheckpointBlobRoster<'_, '_> {
    fn root(&mut self, root: CheckpointBlobRoot) -> Result<(), AuthorityError> {
        self.context.checkpoint()?;
        if root.size > 268_435_456 || u64::from(root.pages) != root.size.div_ceil(65_480).max(1) {
            return Err(AuthorityError::BlobIntegrity("checkpoint blob root extent"));
        }
        if let Some(previous) = self.roots.iter().find(|value| value.digest == root.digest) {
            return if *previous == root { Ok(()) } else { Err(AuthorityError::BlobIntegrity("checkpoint blob root identity")) };
        }
        if self.roots.len() >= 1024 {
            return Err(AuthorityError::ResourceLimit("checkpoint blob root count"));
        }
        self.roots.push(root);
        Ok(())
    }
}

/// 🔒️ Resolves roots only from the verified output bytes and exact derived checkpoint.
pub async fn checkpoint_blob_roots<C: TrustedArtifactCatalog>(catalog: &C, descriptor: &DocumentDescriptor, checkpoint: &ArtifactCheckpoint, pair: &ArtifactPair, context: &OperationContext<'_>) -> Result<Vec<CheckpointBlobRoot>, AuthorityError> {
    context.checkpoint()?;
    if descriptor_digest_v1(descriptor).map_err(|error| AuthorityError::InvalidDescriptor(error.to_string()))? != checkpoint.descriptor_digest_v1 {
        return Err(AuthorityError::CodecIdentityMismatch);
    }
    let required = TrustedArtifactIdentity::from_descriptor(descriptor);
    let codec = catalog.resolve(&required).await?;
    if codec.identity() != &required { return Err(AuthorityError::CodecIdentityMismatch); }
    validate_pair_budget(pair, context.limits(), ArtifactValidationStage::Output)?;
    let mut pack = Sha256::new();
    let mut spr = Sha256::new();
    let mut aggregate = Sha256::new();
    for page in pair.pack.chunks(4096) { context.checkpoint()?; pack.update(page); aggregate.update(page); }
    for page in pair.spr.chunks(4096) { context.checkpoint()?; spr.update(page); aggregate.update(page); }
    if checkpoint.pack.sha256 != ArtifactHash(pack.finalize()) || checkpoint.pack.byte_length != pair.pack.len() as u64 ||
       checkpoint.spr.sha256 != ArtifactHash(spr.finalize()) || checkpoint.spr.byte_length != pair.spr.len() as u64 ||
       checkpoint.aggregate_sha256 != ArtifactHash(aggregate.finalize()) ||
       checkpoint.checkpoint_id != ArtifactHash(Sha256::digest(&checkpoint_id_encoding_v1(checkpoint)?)) {
        return Err(AuthorityError::BlobIntegrity("checkpoint blob roots pair"));
    }
    codec.validate_pair(pair, ArtifactValidationStage::Output, context).await?;
    context.checkpoint()?;
    let mut roster = CheckpointBlobRoster { context, roots: Vec::new() };
    codec.visit_checkpoint_blob_roots(pair, context, &mut roster).await?;
    context.checkpoint()?;
    Ok(roster.roots)
}

"""
s=s.replace(needle,addition+needle,1)
out=Path(__file__).parent/"hub-trusted-root-visitor.DRAFT.patch"
out.write_text("".join(difflib.unified_diff(root.read_text().splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(root),tofile="b/"+str(root))))
