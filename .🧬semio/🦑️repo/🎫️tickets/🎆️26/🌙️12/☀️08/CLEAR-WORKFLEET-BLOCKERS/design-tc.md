# Lane TC: consent probe, stall detection, stable identity, cache relocation

Evidence below was measured on this machine (macOS 27.2.1, arm64, no code signing identity in the keychain: `security find-identity -p codesigning` finds 0).

## 1. What TCC keys on for the repo binaries (measured)

| Binary | Signature | Designated requirement |
|---|---|---|
| `~/.local/bin/repo` (public entry, 68 MB, a copy of one generation) | `adhoc,linker-signed` | `cdhash H"553ead5a..."` |
| `~/.local/share/semio/repo/g/<hash>/repo` (one per generation) | `adhoc,linker-signed` | `cdhash H"<its own>"` |
| `~/.local/share/semio/launcher/bin/repo` (Go seed, 428 KB) | `adhoc` | `cdhash` |
| a test binary re-signed with `codesign -s - -i semio.repo` | `adhoc` | `cdhash H"..." or cdhash H"..." or cdhash H"..."` (identifier absent from the requirement) |

Consequences:

1. For every ad-hoc signed binary the only identity TCC can bind is its **code directory hash**. `--identifier semio.repo` changes the `Identifier=` line and nothing in the requirement, so it gives no stable identity. Re-signing is also unsafe: it changes the bytes, hence the cdhash, hence the identity.
2. A consent given to `g/<hash>/repo` is lost with the next install, because the next install is another directory with another cdhash.
3. A **stable designated requirement** (`identifier "x" and certificate leaf = H"..."`) would survive rebuilds, but needs a signing identity. None exists on a worker, and creating one means writing a key into a keychain (an identity, which needs the user's say; and it is not zero-touch on a fleet, Windows and Linux have no equivalent). It stays a documented optional tier, not implemented.
4. The measured design in the launcher README already carries the right idea: macOS judges the **responsible process**, which a child inherits from its spawner (and keeps after `exec`/re-parenting while the spawner lives); the consent therefore belongs to the one binary that starts the tree. One stable binary that rarely changes and starts every tree, with the per-generation code as the child it spawns, is the only variant that gives one-time consent.

## 2. How the repo binary is built and installed (read from `📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`)

- `repo repo-mcp:install` publishes a verified release **generation** under `~/.local/share/semio/repo/g/<hash>/` (`repo`, `pair.json`, `release-source.json`) and records it in `current.json`.
- The public entry `~/.local/bin/repo` is a **dispatcher**: a byte copy of the *first* published frontend, recorded in `dispatch-native.json` (generation + digest). `install_generation` keeps it as it is whenever the recorded dispatcher still matches (`installed && !promotes`); it only activates the new generation (`store.activate`). The entrypoint `⌨️cli/🚪️entrypoint` calls `installation::dispatch_installed()` and hands over to the active generation (`handoff`). Retirement keeps every generation a record names (`references`: `pointer`, `dispatch`, `nativeDispatch`, `pendingDispatch`).
- So the dispatcher IS the stable-launcher variant, and it is already in place: its cdhash changes only on a *promotion* (a previous dispatcher without a release pair replaced once by a release one; this machine promoted at 2026-12-09 13:40, `dispatch-native.json` now names `d32a3d23...`) or when a collection removed its generation.
- Second stable identity: the Go seed `~/.local/share/semio/launcher/bin/repo`; the boot shim, the launchd probe and the resident service route start it, and `launcher.json` pins its sha-256 (`cf25f2b7...` on 12-05, `0f13c315...` since the rebuild on 12-06: that rebuild is exactly the loss of consent the pin was built to detect).

What was missing was not the stable binary but (a) the guarantee that the **door names it**: every message and receipt named `consentIdentityV1()` = the Go seed, even for a process whose responsible binary is the dispatcher, a generation, `bun` or the terminal; (b) any proof of **when the identity changed**; (c) a probe that completes the listing probes with the two calls a build makes first (open a file, create a file) and a bound on them.

## 3. What was implemented (identity)

`🔐️consent/🚧️blocked/🟨️.mjs` and `🦀️.rs`:

- `responsibleBinaryV1` / `responsible_binary`: a path matching `.../semio/repo/g/<64 hex>/repo[.exe]` maps to the stable public entry `~/.local/bin/repo`; every other path is its own binary. Test vector: three different generation directories name one binary.
- `resolveResponsibleBinaryV1`: asks macOS for the responsible pid (`responsibility_get_pid_responsible_for_pid`, already used by `🧷️responsibility`) and names the executable of that process (the app that must be given the consent, for example Terminal.app), falling back to the launcher seed.
- grant pin `grant.json` next to the access receipts: sha-256 + size:mtime of the binary that last passed the probe. A refused door compares and reports `identity: same | changed | unknown`; a passing door costs one `stat`. A recent pin (10 min) skips the child.
- No re-signing, no codesign call, no TCC database access: nothing here can alter a consent.

What cannot be proven from this session: that macOS keeps the consent for a child generation spawned by the dispatcher. The README states it was measured; the new probe makes it observable (`identity: changed` after a promotion, `same` otherwise) without asking anyone to click.

## 4. Cache relocation design (`.cache/b` and the cargo home to `~/Library/Caches/semio`)

Goal: nothing the build reads or writes in bulk lives below `~/Documents`, so that a machine needs the Documents consent only for the checkout sources and `.cache` stays a pure mount-point/pointer directory. (Today every image under `.cache/b/**` is a mount below the protected folder; mounted volumes answer EPERM to a process without the consent, which is why `sampleAccessV1` walks `.cache/b` and the reset marker.)

Why it is **not a contained change** (so it is not implemented): the literal `".cache"` appears in 125+ TypeScript files (`machinePathV1(root,".cache",...)`, `join(root,".cache")`) and about 20 files read `CARGO_HOME`; `📚️caching/🔣️policy.json` declares `generatedDirectories[3] = .cache` and `storage.strictStorage.directory = .cache/b/r`, but most consumers do not read the declaration. Images are mounted AT checkout-relative paths (`.cache/b/g/m`, `.cache/b/t/m`, ...), the mount point is part of the identity of cached graph/tool trees (`mountSignatureV1`, the lease resource names `build-graph:/repo/.cache/b/g/m/...`), and Rust `cargo` path metadata embeds the target directory.

Design (to be done as a schema-first change, in this order):

1. **Policy schema declares the roots.** `machine-state` schema gets `cacheHome`: `{darwin: ["Library","Caches","semio"], linux: [".cache","semio"] (XDG_CACHE_HOME), win32: ["AppData","Local","semio","cache"]}` and `cargoHome` below it. The only reader is `🏠️machine-state` (`machinePathV1`), which already resolves per-checkout machine paths: `.cache/<rest>` becomes `<cacheHome>/<hash of checkout>/<rest>`. Every one of the 125 callers already goes through `machinePathV1` or a literal `.cache`; the literal ones are found by the **grep-the-primitive** audit (`join(root,".cache"` and `".cache"` in path-constructing positions) and moved to `machinePathV1` first, as a no-op change.
2. **Mount points move with it.** The image mount point becomes `<cacheHome>/<hash>/b/...`; `.cache` inside the checkout stays as a symlink (or is absent) so tools that print `.cache/...` paths keep working. No migration code: caches are disposable, the first run after the change creates the images in the new place and `repo cache gc` collects the old ones.
3. **Cargo home** (`CARGO_HOME`) and `CARGO_TARGET_DIR` come from the same schema entry (they are already passed by the native build as environment; ~20 sites read the variable and one declares the default).
4. **Consent consequence:** with the images outside Documents, `sampleAccessV1` no longer needs to walk `.cache/b`, the probe's write target moves from `.cache` to `<cacheHome>` (declared in the same policy, `writeDirectory`), and a worker needs the Documents consent only to read the checkout.
5. **Test on a temp HOME** (when implemented): `HOME=$(mktemp -d)`, assert `machinePathV1` resolves under `$HOME/Library/Caches/semio`, `repo cache status` lists no path under the checkout, and a read-only `~/Documents` checkout still builds.

Risks to settle before implementing: the 256-char path limit (the new root is longer than `.cache` but the hash is 12 chars), APFS clone-sharing between checkout and cache (same volume, still holds), and Windows (`%LOCALAPPDATA%`) / devcontainer (`XDG_CACHE_HOME`, no change).
