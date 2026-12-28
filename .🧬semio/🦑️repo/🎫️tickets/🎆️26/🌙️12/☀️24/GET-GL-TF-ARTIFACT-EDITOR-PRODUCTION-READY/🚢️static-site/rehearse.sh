#!/bin/zsh
# 🎭️ Runs release.sh end to end over a stand-in app (no component build): proves stage, scan, header-less serving, visit and placing into a scratch folder.
# usage: rehearse.sh
set -e -u -o pipefail
here=${0:A:h}; live=$here; while [[ ! -e $live/.git ]]; do live=${live:h}; done
if [[ -z ${SEMIO_SITE_GRANT:-} ]]; then cd $live; exec env SEMIO_SITE_GRANT=1 SEMIO_LANGUAGE=${SEMIO_LANGUAGE:-en} repo capacity run --memory=1536 -- zsh ${0:A} "$@"; fi
out=$here/../🗑️generated/site-rehearsal; rm -rf $out; mkdir -p $out/dist/assets $out/pages
print "# semio · glTF" > $out/pages/README.md
page='<!doctype html>\n<html lang="en">\n  <head>\n    <meta charset="utf-8" />\n    <title>semio · os</title>\n  </head>\n  <body>\n    <div id="root"></div>\n    <script type="module" crossorigin src="/assets/entry-abcdefgh.js"></script>\n  </body>\n</html>'
print $page > $out/dist/index.html; cp $out/dist/index.html $out/dist/404.html
cp $here/fixtures/stand-in.js $out/dist/assets/entry-abcdefgh.js
(cd $live && node --input-type=module -e 'const { GUEST_RUNTIME_ASSET_FILES, RUNTIME_ASSET_CHANNELS } = await import("./🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts"); const { mkdirSync, writeFileSync } = await import("node:fs"); for (const { id, route, directory, files } of RUNTIME_ASSET_CHANNELS) for (const name of files) for (const file of [`${route.slice(1)}/${name}`, ...GUEST_RUNTIME_ASSET_FILES.some(one => one.channel === id && one.file === name) ? [`renderer-modules/package-assets/${directory}/${name}`] : []]) { const path = `${process.argv[1]}/${file}`; mkdirSync(path.slice(0, path.lastIndexOf("/")), { recursive: true }); writeFileSync(path, "stand-in"); }' $out/dist)
SEMIO_SITE_JOURNEYS="first de notfound narrow second offline" SEMIO_RELEASE_WORK=$out/work SEMIO_RELEASE_DISTRIBUTION=$out/dist zsh $here/release.sh $out/pages
