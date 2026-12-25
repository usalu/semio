# 🌐️ Static site for layout.semio-tech.com

One editor, served at the root. Declaration: `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🌐️site/🔣️.json`, referenced by the `site` entry of the Layout development contribution. The editor opens the `linked-asset` example.

Destination: `/Users/ueli/Documents/layout.semio-tech.com` (`CNAME` and `README.md` are kept). The user commits and pushes.

## Commands
Run from `/Users/ueli/Documents/semio`.

1. Build (release, heavy, central build only):

```sh
repo --language=en run semio-hub-layout-component:build-layout-site --configuration=release
```

Output: `.cache/b/p/m/vite/release/782893b4e15ce45f/out`.

2. Dry run (lists every file to write, remove and keep):

```sh
repo --language=en './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' publish --build .cache/b/p/m/vite/release/782893b4e15ce45f/out --contribution '✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json' --variants layout --destination /Users/ueli/Documents/layout.semio-tech.com --dry-run
```

3. Publish: the same command without `--dry-run`.

`semio-hub-layout-component:build-site` is the combined target (build, then publish, arguments forwarded).

## Static hosting
- No response headers are needed: without cross-origin isolation `SharedArrayBuffer` is left out.
- The publication writes `.nojekyll`, `404.html`, packs component cores into gzip parts, refuses files over 100 MB, sites over the 300 MB budget and references outside the site.
- The build ships no optional engine (`engines: []`): the editor draws on a plain canvas. A surface that needs one reports it as not included.
- The browser needs WebAssembly JSPI; others get a notice.

## Not verified
- The release build and the real output have not run. Booting, editing, saving and exporting on a static host are untested.
- `repo show project semio-hub-layout-component` fails on 24 December 2026 (`partition image rust is missing`). If step 1 fails the same way, run `repo graph --graph-policy=fresh` first.

## Without the graph planner
`sh site.sh [step]` (this folder): assets, support, fonts, catalog, session, check, config, build, publish (dry run); `sh site.sh preview` serves the delivered form. Journeys: `site-acceptance.md`.
