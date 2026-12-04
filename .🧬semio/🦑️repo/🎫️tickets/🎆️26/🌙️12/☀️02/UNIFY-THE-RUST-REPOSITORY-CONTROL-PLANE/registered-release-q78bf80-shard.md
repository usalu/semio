# Registered Release Cargo Lane Shard Refusal

The private macOS release continues compiling on its authenticated Rust home image. The `host-free` line in `release_after_compact.log` records refusal to create a dedicated sparse shard for `q78bf80`. The lane itself was claimed and entered. Its `product.json` binds the expected product key `78bf80de3a5670c9e55796bbf41b28a7272844badd8d91707c2edbea77ffd2ea`. The physical lane path is on the home filesystem, and no shard backing directory exists for this lane. After the refusal the log advanced past workspace selection and registry download into ordinary compiler artifact records from the admitted Source. The read-only log check found 108 such records, 84 from first-party physical Source, and zero `ENOSPC` or `No space left on device` records as of the check. The release was still active.

## Filesystem and policy

| Role | Path | Verified filesystem |
| --- | --- | --- |
| Physical backing volume | `/System/Volumes/Data` | `disk3s5`, host APFS |
| Shard backing parent from `statfs(dirname(directory))` | `/Volumes/semio-exec-proof/q/.cache/b` | `disk31s1`, 28 GiB private outer image |
| Actual compiler lane after optional shard refusal | `/Volumes/semio-exec-proof/q/.cache/b/r/m/u/l/q78bf80` | `disk37s1`, nested Rust home image with effectively 16 GiB extent |

The registered checkout's frozen policy requests 8 GiB for a cold `u/l` shard and 100% headroom. It allows shard birth only when 66% of free bytes on the containing filesystem, aligned down to 1 GiB, covers the resulting 16 GiB image. The earliest read-only sample had 15,503,484 KiB free on the outer filesystem, which permits a 9 GiB aligned extent under that rule. The exact free-space threshold is 26,030,104,825 bytes (24.2424 GiB). Even without physical free-space pressure, Disk Utility reported only 20,717,899,776 bytes free inside the existing outer APFS container. At the observed outer occupancy and extent, physical reclaim alone could not qualify a new cold shard there. The logged refusal comes from the free-share check before other commitment checks. The `rust.elastic.floorBytes` setting also happens to be 16 GiB and governs the home image extent, independently of shard birth.

Later `statvfs` samples found 12.317 GiB available at the outer backing parent, 12.317 GiB at the nested lane and 12.310 GiB physically available. Disk Utility's per-container free space represents a separate virtual upper bound. Physical free space on the shared underlying APFS pool was lower and constrains present writes. The default machine floor formula applied to that physical volume gives 13.5 GiB. This floor is separate from the refusal. The recorded compiler artifacts establish the existing fallback, and the low physical free space remains a distinct live resource constraint.

## Ownership and response

The product lane claimer logs optional image failure or refusal and enters the normal bounded product lane on the Rust home image. The running operation needs that established lane and physical backing. No product change, release restart, or storage mutation was performed for this audit. Preserve the active images. If physical reclamation is needed for the ongoing compile, use existing owner-verified idle cache reclamation. For a future qualification that specifically needs a dedicated cold shard, arrange a containing filesystem with the authored 24.2424 GiB of available backing after the checkout and home mounts exist. Keep the existing share, headroom and physical commitment rules.

Sources in the registered checkout are the Rust cache budget policy, Cargo product pool and lane image ports, native image shard capacity planner, and machine storage budget policy. The live Rust shard rule matches the registered policy; the unrelated native-artifact cache change later in the live policy does not alter this decision.
