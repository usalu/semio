# Doctor directory volume identity

The native Doctor readiness probe opens the declared partition directory through the filesystem workspace authority and reads the anchor and payload relative to its handle. A physical regular anchor and physical directory payload must both match the partition's volume ID. The filesystem layer supplies the POSIX device ID or the Windows handle's volume serial number and refuses symbolic links and Windows reparse points. Graph and Dependencies use this same readiness observation. Publication and missing-backing reporting continue to use their existing marker checks.

The portable fixture covers matching IDs, either child on a different volume, two independent mismatches, and IDs wider than 32 bits. The Unix filesystem test rejects symbolic links at the partition, anchor, and payload. The Node oracle independently derives actual file types and device IDs and checks the volume vectors against its own set calculation and strict Ajv validation.

| Evidence | Repo run |
| --- | --- |
| Rust test-first run detected the missing volume observation | `20261217T030012715Z-68475-xgi37u` |
| Live macOS arm64 Doctor and filesystem Rust modules, 14 tests passed | `20261217T030436433Z-71508-1yhii5` |
| Node and Ajv, 12 physical setups, seven volume vectors, and four malformed-row refusals | `20261217T030357168Z-71055-xckzm9` |
| Real Windows x86-64 GNU/LLVM target type-check of the current production identity code and its filesystem dependency | `20261217T030239813Z-70143-sc930g` |
| Real Windows x86-64 COFF object generated and verified | `20261217T030417938Z-71293-0qg2j6` |
| PE executable link reached the linker and failed on missing MinGW import libraries such as Kernel32 and ntdll | `20261217T030203861Z-69697-lgjze4` |
| Live CLI library and both binary targets type-checked with the current Doctor storage probe | `20261217T031348775Z-78425-4mqij0` |

No Windows runtime was available in this macOS session. The native fleet Workers query also reported zero ready workers, with the enrolled Windows worker `g1-m05` offline. Runtime validation used ticket-owned scratch layouts on the Unix host. The fixture and cross-platform proof drivers release their generated files on exit.
