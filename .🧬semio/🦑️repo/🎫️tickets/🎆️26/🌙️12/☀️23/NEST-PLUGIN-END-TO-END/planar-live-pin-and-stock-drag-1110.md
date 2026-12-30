# Planar live pin and reserved stock drag

Pinning an unpinned placed copy now freezes the pose shown in the active solver preview. The guarded event still compares its original authored row and inventory sources, so a newer peer edit refuses the entire change. Pinning a waiting copy reserves it, and unpinning a placed copy keeps its authored pose. The same planner handles a mixed selection and Pin All. The commands borrow placement rows without copying the document geometry and skip copies whose pinned state already matches.

The parts and stock tables ignore stale preview placements for reserved keys. A stock-kind row offers a generic drag only when an unreserved copy is available. The same row can carry a selected reserved copy by exact identity, including when that is the last waiting copy of its kind. The explicit drop already consumes the reservation into a pinned placement.

## Verification

The extracted Rust check ran the actual pin, mutation admission, diff planning, and inventory functions with typed stand-ins. It passed the shown-pose pin, stale-authoring refusal, mixed atomic event, undo and unpin, stale-reservation preview, and exact reserved drag cases. An independent SQLite check confirmed the expected chosen poses and manual eligibility from the same fixture. Rust parser and scoped whitespace checks passed. The added native regression tests still need to run against the full editor and actual Store.

## Delivery

The Pages checkout was clean. The host had 6,325,043,200 bytes free, below the 8 GiB compiler floor, and fleet status reported HTTP 401 and zero registered execution workers. No fresh component/browser artifact was staged.
