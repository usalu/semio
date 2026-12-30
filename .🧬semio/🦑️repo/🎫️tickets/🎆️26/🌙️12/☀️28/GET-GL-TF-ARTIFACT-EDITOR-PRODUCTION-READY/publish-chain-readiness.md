# glTF publish chain readiness

Decision: glTF publishes like draw (`browser-pack`, then site `promote`), because offline reload and complete licence notices are required. This replaces the `static-site` commands in `release-verification.md`.

## Store source preflight

Use the [focused source check](verify-store-replay-closure.ts) before admitting another descriptor build while Store replay work is being published. It queries both affected WASI closures using the same source reader that rejected the previous attempts. The Store entries and the SPR archive entry must resolve before restarting the canonical descriptor command. The archive is checked for both WASI and the native descriptor emitter target. For an isolated descriptor retry use `--descriptors-only`; the two imported browser modules are checked before the candidate build.

## Remaining commands (from `/Users/ueli/Documents/semio`, after describe succeeds)

```sh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo ./📜️script.ts dev browser-tools editor graph
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-assets release
SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-build stdio-gltf release
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY"
C="$T/🗑️generated/c"
SEMIO_LANGUAGE=en SEMIO_RELEASE_KIND=release repo ./📜️script.ts dev browser-pack stdio-gltf .cache/b/p/m/vite/release/ba44ee79706d1095/out "$C"
SEMIO_LANGUAGE=en repo tools exec --light bun -- "$T/pages-smoke.ts" "$C"
S='./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts'
SHA=$(cat "$T/🗑️generated/verified-release.sha256")
SEMIO_LANGUAGE=en repo "$S" promote --candidate "$C" --receipt-sha256 "$SHA" --destination /Users/ueli/Documents/gltf.semio-tech.com --dry-run
SEMIO_LANGUAGE=en repo "$S" promote --candidate "$C" --receipt-sha256 "$SHA" --destination /Users/ueli/Documents/gltf.semio-tech.com
SEMIO_LANGUAGE=en repo tools exec --light bun -- "$T/pages-smoke.ts" /Users/ueli/Documents/gltf.semio-tech.com
```

- Take the distribution path from the `browser-build` log if it differs.
- The smoke writes the receipt pin only after the candidate passes. On the checkout it requires the same receipt.
- The new candidate uses a distinct short name under the ticket. The prior candidate's longest inventory path would use 245 UTF-16 code units there. Keep the prior diagnostic candidate available until the new promotion is verified.
- The explicit `SEMIO_RELEASE_KIND=release` sets the release channel for the packed build.
- The smoke refuses a site file that holds a home-folder path or the local user name.

## Changes for this route

- `🚚️distribution/🏷️release/🟦️.ts`: `404.html` is now the application with `<base href="/">` and `noindex` for every site; the plain not-found page and `notFound` texts are gone. Declared social picture and icons are copied, with `manifest.webmanifest`. Build records (`🧾️sources.json`, `🧾️transpile.json`, `*.d.ts`, maps) are no longer published.
- `🚚️distribution/🧭️recovery/🟦️.ts`: the 404 transform shared with `static-site`.
- `📴️offline/🟨️.js`: offline navigation to an unknown address serves the application.
- `🌐️site/📤️publication/🟦️.ts`: `promote` no longer treats the canonical link as an outside resource. Without this, a site with a social picture could not be promoted.
- `🪪️site` row and schema for `stdio-gltf`; pictures in `✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🌐️site/` (rendered by `make-site-images.mjs`).
- glTF vite config: `site`, `referencedAssets`, `engines`, format claims. Without `site` the static build did not use the browser store.
- `pages-smoke.ts`: verifies every receipt file, licences and required components; requires offline readiness, then stops the server and requires reload and deep link to work; checks online 404 recovery.
- `static-site` `gltf` row also declares `packages` (not used by this route).
- Draw: its next release gets the recovery 404 and offline fallback, and omits build records.

## Run and result

- Release, offline, boot, notices, site publication and static-site tests: 91 pass in 7 files.
- Real `dev browser-pack draw <existing vite out>` into `.cache/scratch`: exit 0, 171 files, licences collected under the held registry.
- Staging the existing draw vite output as `stdio-gltf` with full licences: 175 files, 76.6 MB, largest 30.6 MB (the gzip core of 191 MB raw). Real `promote` CLI into a temp checkout: 178 files, `CNAME` and `README.md` unchanged.
- Licence collection for `stdio-gltf`: 271 notices, 0 problems (crates, packages, fonts).
- `pages-smoke.ts --shell-only` on that candidate and checkout: offline ready, offline reload and offline deep link passed, online deep link returned 404 with the application.
- `dev browser-assets release`: exit 0.
- `pages-smoke.ts --check-archive-input`: exit 0.

## Disk (`.cache/b/p/m`, 1.2 GiB free)

- Estimate still to be written: 0.7 to 1.0 GiB (describe components, vite output, staging), from draw sizes.
- `ep/darwin` holds 2.4 GiB of old emitter builds with no supported gc (blocker `g1-m10-1050`). Nothing was deleted.

## Unverified

- The glTF vite build, its sizes, `browser-pack stdio-gltf`, and the glTF editing journey in the smoke.
- `--shell-only` only waits for a mounted shell, with draw content. That draw vite output shows `t is not iterable` and never sets `data-semio-os-ready`, both raw and staged; the full glTF smoke requires `data-semio-os-ready`.
- Editor and graph wasm currency against changed Rust dependencies.
- No typecheck was run.
