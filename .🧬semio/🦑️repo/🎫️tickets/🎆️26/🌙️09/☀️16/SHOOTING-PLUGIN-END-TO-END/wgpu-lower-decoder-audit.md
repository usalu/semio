# WGPU lower decoder source audit

The following concrete error-accounting gaps were found by inspection; no Rust build or source changes were made.

- 🖼️decode/📨️raster-data.rs:145-154 advances at/chunk/offset via read before MIME and base64 validation. A malformed header or quartet returns a bare ValueError after those mutations. 🪣️slot.rs:65-71 subsequently preserves only reported retained progress plus failure slot, so those writes are missing from the receipt. Validate transactionally on copied cursor state or attach the actual completed progress to the error.
- 🖼️decode/🧩️codec.rs:100-107 stores the actual JPEG input vector capacity after try_reserve_exact. If the allocator provides more than the grant, the buffer remains owned but the bare AllocationFailed does not attach actual retained_capacity_bytes; the enclosing failure receipt therefore underreports real allocation. Preserve and receipt the actual retained capacity on that failure.
- 🖼️decode/🪣️slot.rs:57-71 uses the entire item grant for the child, then places a distinct retained error in decode_failure. copied_items.max(1) fails to account for the added slot write if the child already reports progress. Reserve an item before the child and add it to the error receipt.

PNG take_result only requires text transfer if optional metadata parsing was explicitly started; the current adapter does not start it. The consulted PNG/JPEG advance and result signatures match the direct calls. Source inspection alone does not establish compilation.
