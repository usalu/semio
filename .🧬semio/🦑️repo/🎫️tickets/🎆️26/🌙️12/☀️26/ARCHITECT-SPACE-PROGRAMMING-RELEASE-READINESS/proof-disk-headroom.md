# Disk headroom during the Architect proof

At 05:18 CET free space on the checkout and Pages volume dropped to 9.2 GiB and reached 8.79 GiB at 05:19. Checks at 05:21 showed 10.48 GiB. The products image and Darwin compiler image are in use. The inspected cache of parked compiler outputs belongs to a procedural component lane and still contains its built Wasm, so it was preserved.

Source-snapshot collection was dry-run only. Receipt `20261227T042210523Z-29024-s3ef6v` reported no eligible entries, preserved the in-use product image, and refused the quiescent pre-pin storage step. Run-record collection was also dry-run only. Receipt `20261227T042223841Z-29745-9wteav` reported zero eligible entries. The protected workspace cleanup plan completed and found no reclaimable generated output, oversized build products, or Rust incremental caches. Its only candidate was a 973-byte browser probe with a Windows-reserved basename in an older Architecture Course ticket. The probe was kept. This checkpoint deleted no cache or source files.

The active Architect release is still compiling. The separately supervised local preview remains queued for 640 MB initial admission. These are separate from the observed disk constraint.
