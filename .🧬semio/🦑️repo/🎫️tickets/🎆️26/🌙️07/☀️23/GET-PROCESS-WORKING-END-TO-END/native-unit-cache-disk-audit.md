# Parked Native Unit Cache Audit

Read-only inventory of `🗑️generated/native-tests/build/debug/build`. No unit over 10 MiB had every file older than Nov 30 and a sibling at least one day newer. Relaxing to same crate and same library fingerprint filename with sibling at least 12 hours newer found the ten units below, totaling 1,277,694,574 logical bytes (~1.19 GiB). Their latest file times are local on Dec 1; each has a newer same-library sibling on Dec 2. This indicates older cached variants, not content equivalence: different feature, profile or dependency hashes may require the old variant again.

Each path below is relative to the build directory above. All contained only 8–9 regular files, link count 1 for every file, no symlinks, and `lsof +D` found no open handles at inspection. Sample contents are `.lock`, Cargo fingerprint files, `.d`, `.rlib`, and `.rmeta`; these are recomputable compiler cache outputs, not test receipts. Recheck handles and active work before removal. Removing them may force recompilation or make direct invocation of old artifacts unusable; a newer sibling is not proof of interchangeability. Preserve the active WASI `native` tree and other `native-tests` evidence.

| Unit | Bytes | Latest file |
| --- | ---: | --- |
| `semio-plugin-actor-input-decoder/11db7e26a8e0c754` | 260,084,326 | 15:09:57 |
| `semio-plugin-actor-input-wire/0254447d1c10d871` | 257,450,741 | 15:10:13 |
| `semio-s-artifact-stdio-txt-tests/cda389d1d3bb3eae` | 187,397,721 | 15:12:09 |
| `semio-s-artifact-stdio-binary-mutations/aba2e7202395d36c` | 175,252,596 | 15:11:03 |
| `semio-s-artifact-stdio-binary-io-registry/c1982d5a48fcb9ee` | 83,598,551 | 15:11:13 |
| `semio-s-artifact-stdio-semio-brep-snapshot/80b16a252f1c1792` | 73,853,168 | 15:12:35 |
| `semio-plugin-runtime-ops/70fdc758643c8fa5` | 68,762,904 | 15:09:29 |
| `semio-plugin-job-receiving/fa96e44a7326f46c` | 57,109,660 | 17:24:09 |
| `semio-plugin-job-receiving/407782f548cb0530` | 57,094,130 | 15:08:53 |
| `semio-plugin-job-receiving/2b40bbbab74fce18` | 57,090,777 | 16:59:05 |
