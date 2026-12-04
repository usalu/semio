# Native Cache Store Source Boundary

The registered macOS release measured the Cache Store compiler unit at 271,088 bytes and refused it against the existing 262,144-byte limit. The earlier Windows and Linux source audits did not select the same Apple attachment and boot sources, so both accepted their Store units.

The Store journal and boot observers embedded and separately decoded the identical 87,123-byte native-storage schema. The framework storage schema now owns a small Rust crate beside the existing JSON. The new crate lazily parses the same authored bytes once using the existing bounded validator. The Store journal and mounted receipt retain their existing reader, and boot now takes its definitions from the same parsed document. The Store still owns image observation, filesystem identity, journal acquisition, receipt validation and diagnostics writes under its 262,144-byte, 32-file and 4,000-line boundary.

| Locked target | Strict first-party units | Store files / bytes / lines | Storage contract files / bytes / lines |
| --- | ---: | ---: | ---: |
| macOS ARM64 | 376 / 376 | 24 / 184,375 / 2,065 | 2 / 87,717 / 14 |
| Windows MSVC x64 | 376 / 376 | 20 / 164,259 / 1,698 | 2 / 87,717 / 14 |
| Linux musl ARM64 | 376 / 376 | 22 / 173,438 / 1,821 | 2 / 87,717 / 14 |

Compared with the real macOS refusal, the corrected macOS Store is 86,713 bytes smaller and has 77,769 bytes of headroom. The checks read the live source with pinned Cargo and rustc under lock SHA-256 `37992961dd1f6242fe3fe63e92ac448440956f1bcf487825d0aedb873531713a`. All three audits reported zero excess, errors and missing generated inputs. They used the existing generated-source map, so the successor manages its own exact generated receipts. A focused pinned-rustc executable compiled the new authored crate, confirmed both consumers receive the same parsed instance, and matched six policy values against Python’s independent JSON reader. The matched fields cover the publishing directory, both boot session sources, journal filename, journal byte bound and maximum descendants. The full native Store regression suite is queued through the normal 768 MiB host gate.

[Production materials](native-store-source-envelope-materials.txt) · [macOS](🗑️generated/native-envelope-store-split/macos-audit.json) · [Windows](🗑️generated/native-envelope-store-split/windows-audit.json) · [Linux](🗑️generated/native-envelope-store-split/linux-audit.json)

## Maintained macOS Store suite

The first managed test used an older private Cargo lock and refused the subsequent workspace manifest revision before compilation. A new private lock copied from the exact live lock, SHA-256 `40f834c11a3957f08181c2f2643981b0e902e7285fbd87c277973aafbd09afc9`, passed the maintained Store library suite under an actual 768 MiB grant. All 16 tests passed after 9.61 seconds of compilation and 0.08 seconds of execution. This includes the physical Products owner receipt, retained and SQLite reservation corpus, Apple mount receiver, interruptible projection, alias custody and boot recovery ledgers.
