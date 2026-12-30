# Store archive reference crate identity

The native descriptor emitter built from cut `6beabbe1d3a2` reported E0433 at `store/🚪️io/🦀️.rs` on `semio_framework_replication::ByteReference`. The captured and live text-io manifests already both contain the direct replication dependency; they have identical SHA `38781f69bf64f2302eed9b785b7d4a0bc7c13a6f6255ea642b531a30c1b286b2`. The package `semio-framework-replication` declares `[lib] name = "protocol"`; the failed source used the package's normalized name rather than its actual library target name. This is not evidence of a stale cargo projection.

The existing direct dependency `semio-os-spr` reexports `protocol::ByteReference` without redefining it. The snapshot trait now uses `semio_os_spr::ByteReference`, preserving the same nominal type, buffer, admission callback and fail-closed default. The peer-added replication dependency and lockfiles were not changed. The live source SHA at installation was `513682c7320f632f319958c77f6f8ad4b1815250a18a2f47f776e982246660b0`.

All six accessible root/framework/Hub lockfiles containing text-io already record its replication edge (20261228T153024581Z-93142-gob2oe). Replication's transitive locked graph did not reach text-io in root, framework or Hub (20261228T153034432Z-93441-4n9vk8). The neutral fixture and Bun/SQLite source contract check failed before the change (20261228T153230739Z-97185-0647bd) and passed five assertions after it (20261228T153248028Z-97651-d88ah4). The real source reader resolved 17 files, 190281 bytes and 2797 active lines for both no-cfg host reading and normalized WASIP2 (20261228T153257937Z-97948-ghbzdv), below the declared source boundary.

No compiler was run here. The source-reader and source contract checks do not prove Rust type checking or actual archive behavior; the release owner must verify the next native emitter and WASIP2 compilation.


## Space-member follow-up

The same facade type now appears in the lifted `SpaceMember` trait and `ArtifactStore` implementation, whose owning manifest already declares `semio-os-spr`. The latter forwards the exact admitted read's output slice and callback to the snapshot. The existing `space_members!` macro delegates through `$crate::os_spr::ByteReference`; the OS mount reexports `semio_os_spr::*`, matching the exact nominal type.

The extended focused source/facade/SQLite check passed 12 assertions (20261228T153542799Z-4748-j6xfa7). The actual normalized WASIP2 reader resolved the complete space-member source closure at 11 files, 175620 bytes and 2511 active lines (20261228T153552817Z-5108-oxqch4), below its 32-file / 262144-byte / 4000-line boundary. Neither check compiles the trait or generated macro or exercises actual archive behavior; the active release run is responsible for that verification.
