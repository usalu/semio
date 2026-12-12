# Ordinary image reclaim signal and settlement

The bounded native runner supplies a fresh child signal. Ordinary reclaim previously paired that signal with the parent control; owned capture rejects the mismatch before spawning. The real failed inventory phase is consistent with that rejection. Read-only system inventory independently succeeded in run `20261210T194345977Z-66204-mgmah9`.

Ordinary reclaim now uses the existing issued-control image command ports and settles their work before releasing the exclusive lease. The shared port now retains all overlapping command settlements; previously a later command could hide an earlier unfinished child. Independent cleanup remains separate from Original cancellation. Platform-specific cleanup parity is being addressed separately and remains a promotion prerequisite.

Focused live-source evidence: initial owner regression red `20261210T194515791Z-66919-zcnbtv`, green `20261210T194545792Z-67124-bqj7cn`; nine safe ordinary tests, 198 assertions `20261210T194552497Z-67175-srwc2n`. Overlap regression red `20261210T194856560Z-68551-lzjgkw`; overlap, cleanup ordering, and actual issued harmless child green `20261210T194922903Z-68800-r2ncpw` (2 tests, 6 assertions). No live reclaim, detach, or full typecheck was run.

SHA-256 sampled in `20261210T194933816Z-68912-cremb1`:

- Maintenance: `6fc9e89467e766d56db43c11c2a0a8829d44ecee1cd6f58e83943178d7ad7c63`
- Reset script: `873601b4d8889fce1c2724957975e9a0d8c63037b2a65ad598fe16abb45e4438`
- Diagnostic schema: `c68cd000a9eb8fde85f170f15744f30a1e21392a2e26b8a8e5b7eee2baddded9`
- Wait tests: `8b70ad4f8b917199bbc1f8a661bab79cc16e8955c4c9b892913f3a51b0ba033a`
- Ordinary reclaim tests: `04e178a851a4a4f09e712c6152d13048076d9255d78b0e996ad7d4eae88b38a5`
- Diagnostic vectors: `d0dd857af3f21fccc7269ba712b276d372875bbad4cb108bacde6b6e3ea4aa0b`

After the settlement change, nine focused ordinary and diagnostic tests passed 156 assertions in `20261210T195001047Z-69177-mgg5m6`.
