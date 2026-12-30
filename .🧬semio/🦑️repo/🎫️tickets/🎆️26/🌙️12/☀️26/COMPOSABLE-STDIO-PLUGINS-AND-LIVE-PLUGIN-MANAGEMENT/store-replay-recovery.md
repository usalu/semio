# Store replay recovery investigation

On 2026-12-29, read-only fleet mesh `read` requests for all four paths in [the source audit](store-replay-missing-source-audit.md) returned `missing` on both `g1-m21` and `g1-server`. The former was selected because a server lost-record listing attributed an adjacent Store sync source to that worker; this does not establish ownership of the missing modules. No source or digest was recovered.

A local `git log --all` query restricted to the four exact paths failed on bad object `refs/remotes/origin/🦢niloufar/⛳wip-from-ueli-748`; it does not establish whether other history contains the files. A server `lost` query returned the first 100 rounds and a continuation cursor, ignoring the supplied paths; no exact match appeared in that first page. Later rounds, local managed snapshots, other peers and history excluding the bad ref remain unverified. A broad parallel mesh attempt was cancelled without a complete result. No build, source mutation, or source reconstruction was performed.

## Registered source cut follow-up

On 2026-12-29, `/Users/ueli/.l/3f08/c` contained one source cut, `522048ce0107`, plus administrative directories. Direct existence checks in that cut found neither `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/prepared-header.rs` nor any of the four Store paths in the source audit. Therefore no retained candidate in this location contains all requested modules, and no roster or manifest comparison can establish a coherent complete candidate. No source bytes or digests were recovered.

## g1-m18 follow-up

At 2026-12-29 13:48 UTC, read-only mesh found the three Store backbone replay sources and replication `🔗️causal/prepared-header.rs` in the g1-m18 live worktree, but the Store lifted `🔏️replay-probe/🦀️.rs` was missing. The large replay source SHA-256 was `73e6addb9ddf67f3f50117a7260fd9c6b618e40c27794f1f6cba559768640ab3`, ordinary replay was `1cd609bdd48d5382efea4cf7d15616fb62b9bda0a42fa60890e4441a597b73e5`, and prepared header was `0e9c4d73cf9bc233fa832a5c9a6797da0aab1193582492f370328af70954280f`. These are live file observations, not a coherent snapshot or validation. Fleet reported g1-m18 busy, execution refusing with no headroom, three queued, and CPU/load constraints. Ingress, SPR archive, paint2d and native_hub_group were not checked; no build was started.

Correction: the missing probe above was the stale lifted path. The current `⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs` exists on g1-m18, 19,770 bytes, SHA-256 `a6fd100202fb1222580919ca2b56a8fc7da538e5001fad6de024ec2b4179a54d`. This is a separate live read, not evidence of a sealed coherent cut.

## Fleet capacity follow-up

At 14:04 UTC, g1-m18 reported busy, execution refusing with no headroom, 5,208 MB available and one queued. g1-m12 reported free with 8,099 MB available but no execution metadata; its live worktree lacked Shell WGPU plugins-chat `📦️native-hub-group-lifecycle.rs` on a targeted read. Neither observation establishes a feasible coherent peer for the native suite. Paint source was not verified. No build was started.
