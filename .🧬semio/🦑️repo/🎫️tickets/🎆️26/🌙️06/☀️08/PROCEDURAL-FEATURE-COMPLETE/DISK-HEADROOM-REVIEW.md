# Disk headroom review

- The repo capacity sample reported 11,815,014,400 bytes free and hard disk pressure. The warden reported calm; 13 grants were running and five requests waiting.
- The cache ledger reported no retired roots. Recorded undeclared entries total approximately 6.9 MB and do not establish that their owners are inactive. Many cache area sizes were unknown rather than measured.
- The release build held shared leases on the products and Rust fixed images and Cargo resources. An exclusive diagnostics image request was already waiting behind a holder. The previous broad collector dry run was cancelled after waiting on a fixed-image lease.
- `repo cache gc --help` documents area filtering and non-blocking area leases, but collection also handles idle images. The observed broad dry-run wait and active image leases do not establish a safe, non-disruptive collector path for substantial recovery during this build. The ledger reports approximately 178 MB and 187 MB of potentially reclaimable graph and products image blocks, respectively, not a guarantee of reclaimable host space.
- No entries were proven both stale and safe to collect without affecting the active work. No cleanup was run and no files were deleted. Reassess with a collector dry run after the active image holders release their leases.
- After the Cargo retry failed its 8 GiB admission floor, the targeted `repo cache cas gc --unreferenced --dry-run` also queued for the diagnostics fixed image, at position 6. It was cancelled cleanly and released its leases before producing a plan. No additional candidate or reclaimable size was verified; no deletion was made.

## Alternate volume investigation

The documented `repo cargo --help` offers shared or isolated stores and a fresh shared lane, but exposes no destination or volume reservation option. `repo cache --help` likewise exposes no scoped store relocation. An isolated store alone does not establish that its blocks or admission check move to `/Volumes/semio-store`. Ownership and supported reservation of that volume were not verified, so no mount, configuration, or existing store was changed.
