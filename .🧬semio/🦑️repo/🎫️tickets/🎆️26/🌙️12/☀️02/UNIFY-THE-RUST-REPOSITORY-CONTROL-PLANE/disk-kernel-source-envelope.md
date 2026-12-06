# Disk Admission Kernel Source Boundary

The official Windows MSVC footprint reported 18,503 active CLI lines against the 18,500 limit. Its observed total includes generated lines. The disk wait loop, typed progress and outcomes, threshold arithmetic, and byte formatting now compile in the existing preflight crate. The CLI keeps the physical watermark and volume authorities, loads the existing policy, and formats the bilingual notice. The Cargo manifests, lock, and boundaries did not change in this extraction.

| Target | CLI active lines | CLI source files | Preflight active lines |
| --- | ---: | ---: | ---: |
| Windows x64 MSVC | 18,428 | 190 | 909 |
| macOS ARM64 | 18,255 | 188 | 963 |
| Linux ARM64 musl | 18,213 | 188 | 986 |

The strict source auditor passed all 402 Windows, 403 macOS, and 403 Linux units. The locked audit used SHA-256 `d9c941f8a45fb3151b9e0d5217623140e3635d855373692f5bac7d2ea767744f`. Full rows are in the ticket's generated `disk_kernel_envelope` directory. The independent Rust model driver passed 11 wait scenarios, seven mark cases, and one byte format check. Product source paths are listed in `native-disk-kernel-materials.txt`.

The frozen integrated CLI beginning `f5421b3188bd` passed the real top-level public test in English and German. Recovery launched the child with exit 7; SIGINT returned 130 without launching. The published phase identified native disk waiting. [Public proof](disk-kernel-f542-public-proof.md).

The subsequent unit-history and source-agreement changes briefly put the MSVC CLI at 18,508 lines after history schema ownership was corrected. Disk notice fields and the cooperative polling clock now also live in preflight, with the original CLI catalogue and replacement function providing the localized template. On lock `1f1d9a96733c3e02f8ae41617acb80c735ef2a8132a81e0a9c18f05c645212e9`, all three strict audits passed. The CLI measured 18,483 Windows, 18,310 macOS, and 18,268 Linux active lines. Preflight measured 965 Windows, 1,019 macOS, and 1,042 Linux active lines. Mac CacheStore measured 229,056 bytes and 32 files. Responses from all seven notice variants matched the original English and German policy templates through an independent Python formatter. The ticket generated report is `disk_history_notice_envelope`, with test output in `routes/native-disk-notice-green.log`.
