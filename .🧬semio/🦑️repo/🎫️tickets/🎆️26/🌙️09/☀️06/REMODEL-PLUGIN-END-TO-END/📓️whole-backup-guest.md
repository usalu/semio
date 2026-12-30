# Whole AppChannel backup replay

`🧪️whole-backup-guest.ts` builds a separate ticket-only variant of the existing `folder-guest-bun.ts` / `folder-guest-web.ts` harness. It transforms the probe in memory using checked unique anchors, omits the mounted folder warmup and page exchange, and sends the selected archive as `LoadDocumentArchive` using the captured source's shared command codec and real shard command ingress pages. It keeps the original slot, work-stock custody, typed result ACK handling, serialized guest turns and continuous maintenance drain. Subsequent `PollDocumentArchiveLoad` requests use the exact admission sequence as u64 operation; a terminal status is acknowledged before success or fault is reported. On ready it verifies the source document ID via `ReadDocumentIdentity` and byte-identical `ReadDocumentArchive` output.

Setup verifies backup SHA-256 `2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e` and size 8,154,128; the prepared driver's established checks bind the bridge, source root `/Users/ueli/.rb/o/9832/c/8fee71f62341`, component `764296b737c0adad65e869b92a4f19112d91cc5ead80d706b1eb59b13191dfae`, primary core `b13ba141a3bd9c4e99fe007c481744f7aed8003d38ad7c15cd4ff01f7c0d95b5` and stage `6123182db6efbb25dc519cfc2bd55e679fc4543107e8eacd4a960dc25f6e58f2`. This is the verified **unoptimized** stage, not the optimized browser core and not a release receipt.

The focused setup command `repo tools exec --light bun -- <ticket>/🧪️whole-backup-guest.ts --check` passed, with 387 captured-source inputs and checked fetch routing. It did not compile Wasm or start a guest. After the owner coordinates capacity, run:

```sh
SEMIO_DIAGNOSTIC_GUEST_TRACE=1 repo tools exec --light bun -- <ticket>/🧪️whole-backup-guest.ts --run
```

The command logs sampled ingress completion, drain turns, exact operation status including actual completed/total fields, terminal ACK and readback. The original owner may retain output under the ticket generated folder. The 32 ms status pacing, continuous drain and 32,768-attempt diagnostic ceiling are explicit; ending without terminal is not an implicit cancellation or retirement. This harness is a direct limited host and cannot prove browser host/UI behavior. It rejects unsupported host effects and UI patches. It has not yet been executed against the guest; a setup/bundle pass does not prove runtime success or an archive fault cause.

The separate real browser phase capture reached `AwaitingMembers` with replacement `Initializing` from about 40.3 through 120.3 seconds. In 8fee `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:616–632`, that state waits without admitting members until the replacement initialization advances. That supports inspecting the replacement initializer, its actual granted demand and progress; it does not by itself identify why initialization waits.

## Optional optimized-core comparison

The exact raw whole-AppChannel replay subsequently reached Ready in 111.662 s and verified the expected identity and archive bytes. The same probe now accepts `--optimized`; it preserves the original stage provenance and uses a separate generated driver/probe directory. The materialized release receipt and transpile observation must bind the same component, source tree, stage and three raw optimizer inputs. Each of the three optimized core outputs is checked against its per-output observation, size and fixed expected digest; the runtime bridge and Jco module must be byte-identical to the already checked raw preparation. At each optimized core fetch the returned bytes are hashed again. No materialized file or raw provenance is modified.

Both `--optimized --check` and the original `--check` passed, checking 387 source inputs without compiling Wasm or starting a guest. After coordinated capacity, the comparison command is:

```sh
SEMIO_DIAGNOSTIC_GUEST_TRACE=1 repo tools exec --light bun -- <ticket>/🧪️whole-backup-guest.ts --optimized --run
```

The optimized main core is `d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919`; the setup emits the other two verified hashes. This still uses the limited Bun host and its own timing, so a difference can inform optimization versus host scheduling but cannot alone prove the packed browser's cause. No optimized guest execution was started in this preparation.
