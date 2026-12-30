# Installation store: publish without prune, free-space floor, no wait without room, equal blobs, prune plan

## Stages (all under `~/.local/share/semio`)

| Stage | State | Changes (per file) |
|---|---|---|
| `install-publish-without-prune-stage` | landed about 20:52 | fleet-fetch `🧬️schema`: `installPublishFloorBytes`, `PublishTexts`; fleet-fetch `🟦️.ts`: `freeSpace` port on the context; `📦️install`: no prune in publish, room check before scan and pack, seed counts a skip as neither; `🧰️setup`: no `keep`; three test files |
| `install-no-wait-without-room-stage` | being landed | `📦️install` acquire: a published state is still restored; without room no claim and no wait, asked again before every turn of the wait; `claim-loop-vectors.json` (`room`), `claim-loop.py`, tests |
| `install-equal-blobs-stage` | on top | new `📦️install/🗜️tar` (own pax/ustar writer); pack uses it; restore extracts with `-m`; unit cache version 2; restore keeps `._*` entries (`--options !mac-ext` on macOS); rescan before signing; names outside the packed roots are reported; dead claim-loop model, `settleFleetTarFlowV1` and its test removed |
| `install-ready-marker-stage` | own stage, base live | `📦️dependencies/💾️storage`: the fleet shape leaves the ready marker out; new test folder `📦️install/🧪️tests/🔖️ready-marker` |
| `install-prune-on-store-host-stage` | plan only, on top | new `📦️install/🧭️plan`; maintenance job `plan-installs`; the cache server of the store host runs it; removes nothing |

## Why two machines got different blobs (read only, two real packs, g1-m02 and g1-m18, darwin)

- 985 common unit paths, 0 equal blobs.
- 200 small differing units compared member by member: the only differing tar field was `mtime` (install time). Names, order, modes, owners and contents were equal.
- Gzip header of both: `1f8b 0800 00000000 04 13`: no time; OS byte 19 is Darwin's, Linux writes 3, so it differs across platforms.
- `tar` is the host's (`/usr/bin/tar` bsdtar 3.5.3 on macOS, GNU tar on Linux, bsdtar as `tar.exe` on Windows); bsdtar has no option for a fixed time, hence the own writer. Modes followed the installer's umask.

## Equal blobs: what depends on file times

- Fingerprint and scan hold names, kinds, sizes and the execute bit, no times. Restore now extracts with `-m`, so restored files are as new as the restore, not 1985 (build tools that compare times see fresh files).
- The local unit cache signature contains mtime and stays local; its version is raised so blobs packed the old way are not reused.
- Manifest and index versions are unchanged: old packs stay readable, new packs only have other checksums.

## Missing entry on g1-m06 (scope `✏️s`, expected 66076, actual 66075): CAUSE FOUND

- The publisher counted `bindings.json`, the ready marker at the root of its generation. Live pack `inst-986e78f8…` (g1-m02): 66076 = 65763 packed paths with "." + 307 member `package.json` + `package.json`, `bun.lock`, `bunfig.toml`, `patches`, `patches/0.patch`, `bindings.json`. The digest of that list equals the manifest's.
- A fresh install publishes before the marker exists; the seed and reuse paths publish a ready generation. A restorer has no marker yet and is one entry short.
- Fix: stage `install-ready-marker-stage` (the fleet request scans without the marker). A marked pack stays refused; the refusing machine publishes it again with replace after its own install, once the store has 44 GiB free. Seed and reuse never repair.
- Marked at 22:11 on 28 December: `inst-986e78f8…` (g1-m02), `inst-ca9fdddae…` (g1-m22), and by count `inst-9d7b9026…` (g1-m22). Linux packs clean; the four win32 packs undetermined.

## Findings for later

- Before this work, no worker record names the installation it uses (only diagnostic ready logs mention `inst-` keys), so the plan lists every installation as "use unknown, kept"; only unnamed blobs count as freeable. Scope is not in the manifest.
- `keepStates` of the setup space is no longer read once publish stopped pruning.
- The 15 former claim-loop vectors were run by no test.
