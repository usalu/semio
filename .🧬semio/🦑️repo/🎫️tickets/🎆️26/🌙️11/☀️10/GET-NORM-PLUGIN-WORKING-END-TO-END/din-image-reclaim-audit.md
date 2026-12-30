# DIN compiler image reclaim audit

The active compiler image at /Users/ueli/.l/3f08/x/p-16c1dec9/m had 3,304,095,744 available bytes at the sample, while the host workspace had 36,407,037,952. Reclaiming unrelated host files therefore does not directly free the compiler image. The image writer requires 4 GiB headroom.

The unit lane directory contains only q5e8ed3 and pcc904b. The repo all-leases snapshot shows Base PID 81448 holding q5e8ed3 and the compiler-writer image, and DIN PID 56462 holding pcc904b, so neither is a safe reclaim candidate. Image usage measured via du: u/l 4.77 GiB, u/sealed 727 MiB, cargo/home 1.58 GiB, cargo/prototype/captures 417 MiB, and b/p 652 MiB. Cargo home has a live shared registry lease; no per-unit idleness proof was established for u/sealed or b/p.

lsof +D over the prototype captures returned no open files at the sampled instant. Older fsDwBv and uA9fzg capture trees are about 59 MiB each, but the entire captures area is only 417 MiB, insufficient alone to restore the missing 0.88 GiB; rDFV6T remains the active failure evidence. No active user can be excluded for future opens on the aggregate captures path.

Supported repo cache gc --dry-run --reclaim=2GiB --json initially reported no stale compiler temporaries, no stale unit hashes, no stale ticket target directories, and no eligible lane or incremental set among four; its further inventory was waiting for broker memory. No deletion was performed and no sufficient safe image-local reclaim was proven.
