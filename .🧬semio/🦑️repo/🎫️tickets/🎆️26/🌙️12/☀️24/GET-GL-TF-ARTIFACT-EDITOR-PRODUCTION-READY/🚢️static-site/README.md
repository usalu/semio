# 🚢️ glTF editor as a static site at gltf.semio-tech.com

From the repository root; `T` is this ticket folder. Durations marked "estimate" come from other builds on this machine, not from this component.

## From a green compile to a filled Pages folder

1. Component descriptors (compiles `stdio` and `stdio-mesh`; 10 to 30 min each, estimate):

```sh
SEMIO_LANGUAGE=en repo components describe stdio stdio-mesh
```

2. Release-profile components, optimised with the repo's `wasm-opt` (1 to 3 h cold, estimate; skip for the prototype route):

```sh
SEMIO_LANGUAGE=en repo run @semio-tech/framework-os-dev:build-stdio-gltf-react-release
```

Prototype route instead: `zsh "$T/serve-gltf.sh"`, stop it with Ctrl+C once it serves.

3. Acceptance files used by the walk (under 5 min, estimate):

```sh
repo capacity run --memory=1024 -- repo tools exec --light bun -- "$PWD/$T/acceptance/generate.ts"
```

4. Release, check, place (10 to 30 min, estimate: bundle, start trace, stage, scan, walk):

```sh
zsh "$T/🚢️static-site/release.sh"
```

5. Optional, a social picture from a rendered example, then step 4 again:

```sh
node "$T/🚢️static-site/make-images.mjs" "$T/🗑️generated/site/visit/picture.png"
```

(after a red or green run the pictures are in `/private/tmp/semio-gltf-release/check/visit/`; use that path).

6. Commit and push `/Users/ueli/Documents/gltf.semio-tech.com` by hand. The scripts never run git there.

## Size: two routes

The stage always ships component cores gzipped under content-hashed names. `release.sh` takes release-profile components when step 2 ran, else prototype ones (`SEMIO_RELEASE_PROFILE` forces one). `scan.mjs` stops on any file over 95 MB and warns above 50 MB. The unoptimised draw core is about 197 MB raw and about 35 MB gzipped; ours is unmeasured.

## Walk

`check.sh <site>` = `scan.mjs`, a header-less server, `visit.mjs` with `all` journeys: `first de notfound narrow second example edit files animation picture offline`. Results in `<out>/visit/journeys.txt`. The same walk runs against the dev server (without `offline` and `notfound`):

```sh
PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" repo capacity run --memory=1536 -- node "$T/🚢️static-site/visit.mjs" http://127.0.0.1:6251/ "$T/🗑️generated/site-dev" first example edit files animation picture
```

## Without a component build

`zsh "$T/🚢️static-site/rehearse.sh"` runs the chain over `fixtures/stand-in.js` (no example, edit, animation or picture journeys).

## Notes

- `release.sh`, `check.sh` and `rehearse.sh` queue themselves under `repo capacity run`.
- `README.md` in the Pages folder is written from the stage only if it is missing or just a heading.
- `snapshot.py`, `canvas-assets.ts`, `serve.mjs`, `export.mjs` are used unchanged from the draw ticket's `🚢️static-site`. Site texts live in `🚚️distribution/🪪️site/🔣️.json`.
