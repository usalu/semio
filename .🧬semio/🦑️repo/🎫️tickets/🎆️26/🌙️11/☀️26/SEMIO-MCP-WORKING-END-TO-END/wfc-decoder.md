# WFC snapshot probe decoder

`wfc-decoder/decoder.rs` reads the real MCP snapshot content JSON and bounds the complete input and each decoded Pack and SPR stream to 8 MiB. It uses the same framework Base64 decoder as `ArtifactDocumentPayload::pair`, the actual SPR history decoder, and requires exact schema `s.wfc.bitmap` and composition dialect `s.wfc.bitmap@1/*`. It invokes the same `artifact_pair_snapshot::<BitmapSnapshot, BitmapMutation>` and synchronous resolver used by WFC inference's `settled_snapshot`, then emits the canonical typed snapshot JSON. The snapshot and mutation types are the exact reexports from their owning snapshot and inferences crates. Missing or foreign dialect, invalid input, oversized data, replay errors and foreign snapshot schema fail closed. It does not interpret binary archives itself or assume Pack alone is current state.

The probe manifest now depends directly on those owners instead of the plugin and WFC bitmap umbrellas. The mutation-owning inferences package itself still depends on the plugin umbrella; removing that transitive dependency would require a product graph change. The revised manifest stages successfully. A single-job managed Cargo build was submitted and is waiting for its actual capacity grant; an executable and a decoded real pair remain unverified.

The original tools-exec request was later cancelled because the shared decision counted its ineligible expanded request as phantom headroom. A replacement explicit 2,112 MB `repo capacity run` request obtained its grant, but direct Cargo was refused before compilation by the configured enforcing `repo` rustc wrapper. The supported `repo cargo --store=shared` ran its required generated-source preparation and opened a lane, then refused the stale installed repo binary's tool-registry contract; the generated capture records zero units and exit 2. The enforcing wrapper was not replaced. The decoder executable and live WFC probe remain pending a current repository launcher and matching model.

The standalone manifest is a ticket input with relative paths to the existing WFC and framework packages. The staging script renders those paths in a manifest under the ticket's generated directory and keeps the Rust source in its original location. From the repository root, use the staged manifest after native capacity is available.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END'
out="$ticket/🗑️generated"
repo tools exec --light python3 -- -B "$ticket/stage-wfc-decoder.py"
repo tools exec cargo -- generate-lockfile --offline --manifest-path "$out/wd/Cargo.toml"
repo tools exec cargo -- build --offline --locked --manifest-path "$out/wd/Cargo.toml" --target-dir "$out/wdt"
```

The installed Cargo rejects `--lockfile-path` for lock generation. The staged manifest keeps its ordinary sibling `Cargo.lock` under `🗑️generated/wd`. Repository ingress returned valid package metadata for the ticket manifest. The managed lock command waited for a 2,112 MB grant, so the pinned native fallback generated the staged lock offline in 0.62 seconds with about 133 MiB maximum resident memory. It resolved 583 packages. Rust parsing and the five independent SQLite identity cases passed. The managed build command still needs execution. Once compiled, set `WFC_SNAPSHOT_DECODER` to the resulting executable for the opt-in approval probe.
