# Content splice resynchronization controls

content-resync-vectors.json specifies prefix/suffix trimming, tie selection, empty and one/two-item tails, and generated cost 512 and 513 cases. The JavaScript full-array control is compared against an independently written Python bounded-lookahead enumerator ordered by (cost, removed); each splice is applied back to reconstruct the target. Nine explicit and 1,000 seeded cases passed in run 20261228T011956580Z-16001-vxozc4.

Agreement needs up to 512 skipped operators plus three lookahead operators, and its length must use the true trimmed tail lengths, not merely a buffer boundary. At cost 513 the model falls back to the entire remaining tail; tie order chooses the smallest removal count. This verifies neutral models, not the current or future native Rust implementation, canonical digests, PagedList allocation or real PDF rendering.
