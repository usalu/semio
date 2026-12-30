# Descriptor build storage observation

The active descriptor regeneration `20261229T142032330Z-42466-lx710d` verified its 17-task plan and entered prototype prerequisites. At about 17,750 MiB free, the native runner reported that this volume could not supply the Rust cache image's required 8 GiB above the protected floor. It continued with degraded cache availability and began native-transpile compilation.

The repository's bounded, lease-aware dry-run `repo --language=en cache gc --dry-run --reclaim=6GiB --within=20 --json` completed in `20261229T145709563Z-98133-vwasbs`. Its structured estimate was 126,914,560 bytes. An active products image was excluded and the estimate fell well short of the disk headroom needed for the Rust cache image. This measurement is from a bounded scan. No files were removed by the probe.

A workspace `repo clean` run exited successfully while the descriptor compiler continued. Immediately before cleanup, the sampled volume had 16.57 GB free, and the next sample after cleanup and concurrent compilation showed 16.30 GB. A later sample showed 16.64 GB. These samples do not isolate the cleanup's reclaimed bytes. A signed fleet dry-run for leaked images and processes against g1-m07 timed out without a worker estimate (request `a97e39c67334`).

The fleet runtime catalogue permits a single task operand for remote `run` and restricts modifiers to configuration, dependency exclusion, source and snapshot. It has no forwarding field for `describe --all --profile prototype`. Fleet readiness also offered no demonstrated authoring peer. The seemingly free m12 was an unsealed receive-only worker with sync disabled, while m16 advertised run support but refused admission under disk pressure. Descriptor generation continued on the local native runner.

After disk free space reached 15.66 GB, the repository's lease-aware collector ran with `--reclaim=2GiB --within=120` in `20261229T154227468Z-19112-qz6rwj`. It reported 213,098,496 bytes reclaimed and no failed removals. The next host sample showed 16.23 GB free. The earlier fleet dry-run request still had no worker answer at follow-up.

The prototype Darwin emitter reported `result: built` for attempt `d0e45065-e780-4735-82b1-cc93f69762ab`. The current product location held its 16,160,888-byte executable and manifest. Independent SHA-256 of the executable was `df5275c1a73e14f5160e49e63f25aac466a5d20d2adbaa0a32449ed1ff3210ec` in `20261229T161109807Z-94949-gyasfk`.

The enclosing Nx task then reported `ENOENT` opening the original cache backing `.cache/b/n`. The cache ledger independently marked that partition absent while a tool-version namespace remained. Subsequent tasks refused the unavailable received pool. The original process then announced a restart using the current implementation and obtained a fresh `workspace:components` grant of 640 MB. The emitter bytes, descriptor-generation completion and new Nx receipt belong to different gates. [Nx custody investigation](🔎️nx-pool-custody.md)

The replacement invocation verified a fresh 17-task plan and reached execution. Its provisioning restored `.cache/b/n` as a directory, observed in `20261229T162725440Z-43057-rjsn5f`. It began recompiling native-transpile prototype dependencies. Emitter reuse and descriptor publication remain pending.

At 20:22 UTC a second bounded, lease-aware reclaim plan (`20261229T202133020Z-57047-urso2l`, `--dry-run --reclaim=4GiB --within=35`) reported only 208,896 reclaimable bytes. The products image was in use, and its internal slack was below the shrink threshold. The probe did not reclaim space. The descriptor run still waited for memory; this disk maintenance estimate did not address its reservation.
