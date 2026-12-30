# Fleet facts refresh, native: what moves into the tree

A library crate, `semio-framework-repo-fleet-facts`, at `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🔄️facts/` (paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`). No command uses it yet; `remote-cache status` will.

Apply `changes.patch` from the repository root (`git apply -p1`; all new files plus one root `Cargo.toml` member). `base.sha256` lists the files. `Cargo.lock` gets one workspace package and no outside dependency.

## Interface
- `local(root, environment, now)`: the copy, no network; `LocalCopy::age_milliseconds`.
- `refresh(request, cancelled)`: one refresh on this thread.
- `start(request)` then `Pending::wait(bound, cancelled)`: in the background.
- `refresh_within(request, bound, cancelled)`: the refresh, or after `bound` the local copy with `StillRunning`.

## Same as `refreshFleetCacheFactsV1`
TTL 30 s, copy kept 7 days, store read bound 1.5 s, probe 700 ms, endpoint order (last good, published or mirrored addresses, DNS-SD), "keep the good copy when nothing answers", file formats of `cache-facts.json`, `last-good.json` and the address mirror.

## Different
- **It creates no identity.** It publishes `.cache/f/identity/registration.json` to the store if the machine has one. Key generation needs a secure random source that the workspace does not expose; TypeScript builds and joins still create it.
- "Shared network first" reads the source address the system would use per candidate (an unsent UDP datagram), not the interface list.
- The store is asked through the store gate (`semio-framework-store-gate`) before it is read.

## Checked and not checked
- `rustfmt` parsed the Rust files. Nothing is compiled.
- The 10 cases in `🧪️tests/🔣️cases.json` pass against the TypeScript refresh.
- Not run: the Rust tests, DNS-SD discovery, a sealed or `https` fleet, the mounted-store guard, Windows.
