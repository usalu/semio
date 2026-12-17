# Capability Measure Owner Stage

`stage-capability-measure-owner.mjs` moves `measure_for_capability`, its parameter-value lookup and shared parameter lookup from Process3D inferences into the existing records machine/catalogue owner. The snapshot reexports them and inferences preserves the original public measure path. It adds no crates or new paths. This candidate uses the current live source; rebase Counterbore/Wall candidates after their integrated dry or apply this move afterward.

The repository Rust closure reader measured inferences 254,776 → 229,902 bytes (−24,874), records 58,916 → 84,035 (+25,119), model 235,090 → 235,144 (+54), all below 262,144. The three edited absolute paths measured 145, 168 and 143 UTF-16 code units, within the physical 256 limit. Pinned rustfmt parsed all three. No compiler typecheck or production edit was made.
