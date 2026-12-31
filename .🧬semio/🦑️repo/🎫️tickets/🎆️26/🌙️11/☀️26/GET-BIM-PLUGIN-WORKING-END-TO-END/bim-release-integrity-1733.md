# BIM release integrity, 30 December 17:33 UTC

The exact native resolver and readback remain active while the host guard withholds Cargo's first memory reservation. The source receipt is unchanged and no lock-group output exists. The live host reported −1,215 MB of admission headroom at 17:31. No release artifact has been staged in the real Pages checkout.

The final interaction and release regression run `20261230T173312784Z-15536-n979cp` passed 205 tests across 28 files with 782 assertions. At 17:33:48 all three native handles were still live at workspace 1 of 254, and there was no native output to verify.

## Verified changes

- The private native build now publishes its proof and retains its workspace after final source readback. Failed, cancelled and partially published attempts remove their owned state. The independent strict projection helper checks an already issued dependency projection against the exact sealed source, but is deliberately unconnected to production readiness until a candidate-specific provider is provisioned. The workspace tests cover the source projection and failure lifecycle. [Runtime custody](bim-browser-runtime-custody.md) and [publication lifecycle](bim-private-publication-lifecycle.md).
- Packaging checks the native browser product against its task-owned store receipt before and after the raw export. A same-size file change and an added file both fail. The package seal reads the size and file limits directly from the held candidate, with five independent SQLite-checked budget cases. The finisher uses the explicitly reviewed checkout to check destination and journal path lengths, and the fixture demonstrates refusal before output creation for an overlong journal path.
- Installer `--plan` is the nonmutating inventory path. Both `--check` and `--apply` require the complete acceptance bundle and guarded build receipt, each pinned by SHA-256. The disposable installer ran both check paths, rejected malformed or reissued evidence, recovered an interrupted publication and installed 10 of 10 synthetic entries. No real candidate was exercised. The final targeted combined run `20261230T173212911Z-12548-dvl97n` passed 25 tests and 140 assertions. Finisher and raw package tests `20261230T173128698Z-10405-4rnygt` passed 14 tests and 97 assertions, including a real Vite fixture build.
- The 77-file authored browser harness verified at SHA-256 `23583b0e880282b0cecd687c14b1845a145abadde8cfce657ee2470a7715df8b` in `20261230T172901329Z-3647-nwo9bi`. The real browser must still bind that harness to the final candidate and produced evidence.
- The staged DXF layer remains the reviewed 1712 release input. The [controlled inflater experiment](bim-dxf-effect-close-1726.md) proved refusals preserve ownership in the isolated model. Its framework-wide retirement and cancellation work remains unmounted.

## Real Pages baseline

The destination is `/Users/ueli/Documents/bim.semio-tech.com`. Its complete dirty checkout matched `🗑️generated/pages-resume-baseline-1229.json`, SHA-256 `f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a`. Readback `20261230T173303580Z-15028-ckypc1` verified all 2,701 files by path, size, hash and executable bit, verified the Git index, and checked all nine current removal paths against the publication journal limits. Read-only Git inspection `20261230T173303573Z-15027-l1vuvr` returned HEAD `d1c7136d41ec3210b28b52beaf481dac68b9be8f`. The release descriptor still hashes to `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. Both historical cohort inventories remain available.

[Exact release sequence](bim-release-continuation-1722.md).
