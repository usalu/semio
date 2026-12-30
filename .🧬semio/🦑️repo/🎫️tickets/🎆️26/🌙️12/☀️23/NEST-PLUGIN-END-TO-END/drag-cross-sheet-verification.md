# Dragging between stock sheets

The planar drag slot stores both the visible grab pose and the authoritative placement baseline. Each move measures the offset from the same grab point, and the renderer can show the shape over gaps. Releasing verifies that the moved centre is on stock material, including for non-rectangular stock with cut-outs. A release onto a gap or beyond the stock cancels that placement. Drops from the waiting catalogue use the same material hit test and suppress the drop marker over empty space. The retained command skips the pure fallback placement calculation, which avoids running snapping twice for one event.

The language-neutral fixture covers a release on the first sheet, a gap crossing, release on the destination sheet, a return to the exact grab position, and release outside all sheets. The extracted Rust drag and scene functions and an independent SQLite oracle agreed on all five cases. The stock hit harness also passed cut-out and stale-preview cases. The changed editor and test sources parsed, and the full runtime tests remain pending.

The compiled spatial engine exercised pinning a specific visible working pose that differed from its incumbent. It preserved the same pin and pose as searching continued and verified the resulting geometry. AJV checked the neutral fixture against its schema. [Spatial pin details](spatial-live-pin.md).

The compiled 3D solver also met a physical-volume Subset Sum target of 12, then retargeted to 10 while preserving a pin through checkpoint restore. An independent exhaustive enumeration matched both volume choices.

The actual planar engine passed its drag-and-pin, problem replacement, and deterministic checkpoint tests using the repository test functions. [Native engine harness](planar-engine-check.py).

The linear Start action now reaches a bounded solver job that publishes partial results to the editor. The focused linear solver harness passed cancellation and a retargeted 20,000-element solve. Some hit, drag, pin and viewer routes still use synchronous inference, and the retained job and canvas need integrated runtime verification. [Linear checkpoint](linear-progress-checkpoint.md).

The native editor check remains live and is waiting for memory. The latest capacity audit reported hard disk pressure. A fresh Pages build has not been produced or staged.
