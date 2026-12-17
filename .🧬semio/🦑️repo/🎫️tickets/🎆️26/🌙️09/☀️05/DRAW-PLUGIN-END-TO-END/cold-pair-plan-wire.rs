//! 🧊️ Canonical bounded cold-pair plan packets.
impl PlanBytes {
    /// 🧊️ Names the scoped signed cold-pair plan capability.
    pub fn cold_pair_capability() -> Self {
        let mut out = Self::empty();
        out.write_str("document-archive.cold-pair-blob-plan").expect("fixed capability fits");
        out
    }

    /// 🧊️ Encodes a cold-pair root with its full decimal operation.
    pub fn cold_pair_root(operation: u64, ordinal: u64, digest: [u8; 32], size: u64, pages: u32) -> Result<Self, ValueError> {
        if operation <= (1u64 << 63) || ordinal >= 1024 || size > 268435456 || u64::from(pages) != ((size + 65479) / 65480).max(1) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid cold-pair archive plan root"));
        }
        let mut out = Self::empty();
        write!(&mut out, "{{\"kind\":\"root\",\"operation\":\"{operation}\",\"ordinal\":{ordinal},\"root\":\"").map_err(|_| ValueError::invariant("cold-pair archive plan overflow"))?;
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in digest {
            let pair = [HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]];
            out.write_str(std::str::from_utf8(&pair).map_err(|_| ValueError::invariant("archive digest encoding"))?).map_err(|_| ValueError::invariant("cold-pair archive plan overflow"))?;
        }
        write!(&mut out, "\",\"size\":{size},\"pages\":{pages}}}").map_err(|_| ValueError::invariant("cold-pair archive plan overflow"))?;
        Ok(out)
    }

    /// ✅️ Encodes the number of roots in the scoped cold-pair plan.
    pub fn cold_pair_complete(operation: u64, roots: u64) -> Result<Self, ValueError> {
        if operation <= (1u64 << 63) || roots > 1024 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid cold-pair archive plan completion"));
        }
        let mut out = Self::empty();
        write!(&mut out, "{{\"kind\":\"complete\",\"operation\":\"{operation}\",\"roots\":{roots}}}").map_err(|_| ValueError::invariant("cold-pair archive plan overflow"))?;
        Ok(out)
    }

    /// ⛽️ Pays for a bounded cold-pair root packet.
    pub fn cold_pair_root_funded(operation: u64, ordinal: u64, digest: [u8; 32], size: u64, pages: u32, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let bytes = std::mem::size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || !effect.performed(256)? { return Ok(None); }
        Ok(Some((Self::cold_pair_root(operation, ordinal, digest, size, pages)?, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    /// ⛽️ Pays for a bounded cold-pair completion packet.
    pub fn cold_pair_complete_funded(operation: u64, roots: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let bytes = std::mem::size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes || !effect.performed(256)? { return Ok(None); }
        Ok(Some((Self::cold_pair_complete(operation, roots)?, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
}
