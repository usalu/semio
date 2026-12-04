# Wasm Final Admission Diagnosis

The managed Wasm component final can be forced after stall even when its predicted memory exceeds the remaining parent budget. The availability policy allows forced non-native components to bypass physical room after the wait bound; the scheduler independently pushes a forced entry without checking the parent budget. Serial fallback can clamp the predicted amount to the grant, including during stalled overhead growth. These paths can admit work beyond the reservation and cause warden termination.

A targeted correction would require both measured physical room and a full parent budget including noncompiler overhead for managed primary linking Wasm cdylibs; exclude them from prediction-clamping serial fallbacks, retain bounded grant growth, cancellation, and the existing queue deadline and memory refusal. Do not equate physical spare with a grant. Confirm with schema-backed neutral cases and an independent oracle. No heavy build was performed.

The existing component-lean Cargo policy uses size optimization, 16 codegen units, and LTO off for selected release compositions. The five Norm compositions including Materials are only in the prototype lean list, not the release list; release uses thin LTO. No evidence here establishes a Materials release peak under the lean policy, so changing policy or assuming a 4 GiB bound would require independent measurement and authorization.

## Repair and validation

Managed primary linking Wasm cdylibs retain their full prediction through growth and both serial fallbacks. Forced scheduling requires the remaining command grant after noncompiler overhead, while physical headroom and warden conditions are checked separately; cancellation and bounded queue expiry remain active. Queue expiry can return physical-memory for a physically held idle final, with a Rust diagnostic, instead of misrepresenting physical spare as command allowance. The schema-backed test checks both shortages against SQLite and exercises refused grant growth and cold no-history refusal. The selected Bun suite passed; rustfmt parsed the wrapper successfully, but no Rust compilation was run while the release was active.
