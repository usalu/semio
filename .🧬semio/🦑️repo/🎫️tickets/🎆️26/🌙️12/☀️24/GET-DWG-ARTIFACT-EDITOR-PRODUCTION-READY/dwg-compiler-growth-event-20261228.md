# Compiler growth event — 2026-12-28

For active release `73104`, structured Cargo stream `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wKC7oKQ/l/cargo-release-00-lean.jsonl` read at 06:40:04 UTC contained a `compiler-artifact` for exact target `semio_os_store_space`, `fresh:false`. It contained 659 artifact events, no error-level diagnostics, and no `build-finished` event at that instant. Two reported +512 MB growth request timeouts therefore did not make this unit fail: the artifact proves it completed. The absence of `build-finished` does not prove that the entire release will succeed.

A prior capacity observation showed parent pid 82353 retaining its 2304 MB admission and active compiler CPU leases. No grant escalation, scheduler intervention, global policy change or restart is justified by the now-resolved unit wait. This is a point-in-time event reading; later failures require their own evidence.
