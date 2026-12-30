#!/usr/bin/env bash
# 🌐️ Site F5, a test version never meant for release: the module, cores and engines of guest F, the frozen copy's current TypeScript; production Vite and publisher only.
T=$(cd "$(dirname "$0")" && pwd); S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-f5
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export SEMIO_LANGUAGE=en SEMIO_SITE_STATIC_LOCAL_STORAGE=1; : > "$E/started"
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-before-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > $E/import-walk.log)
/usr/bin/time -l "$T/🏗️vite-frozen.sh" $S/vite-out-f5 > $E/vite.log 2> $E/vite.time; x=$?
[ $x = 0 ] || { echo "vite exit $x"; grep -a -A8 'error during' $E/vite.time | head -12 | cut -c1-400; exit $x; }
grep -a 'Staged\|built in' $E/vite.log; grep 'maximum resident' $E/vite.time
rm -rf $S/site-f5
(cd $F && SEMIO_WORKSPACE_ROOT=$F SEMIO_BUILD_MODE=release SEMIO_STATIC_SITE=1 $B "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts" publish --build $S/vite-out-f5 --contribution '✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json' --variants block2d,block3d,block5d --destination $S/site-f5 > $E/publish.log 2>&1) || { echo "publish failed"; grep -a -i error $E/publish.log | head | cut -c1-400; exit 1; }
grep -a '^Published' $E/publish.log
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-after-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > /dev/null)
echo "import graph changed during build: $(diff $E/import-graph-before-vite.sha256 $E/import-graph-after-vite.sha256 | grep -c '^>')"
shasum -a 256 $S/site-f5/.semio-site.json
echo "bundle data dir: $(grep -rhoE 'VITE_S_DATA_DIR:"[^"]*"' $S/site-f5/assets | sort -u | tr '\n' ' ')"
echo "bundle browser store defines: $(grep -rhoE 'VITE_S_BROWSER_STORE:"1"' $S/site-f5/assets | wc -l)"
python3 -I - $S/site-f5 "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/🔣️.json" $F <<'PY'
import json, re, sys
from pathlib import Path
site, declared = Path(sys.argv[1]), json.loads((Path(sys.argv[3]) / sys.argv[2]).read_text())
for editor in declared["editors"]:
    page = (site / editor["variant"] / "index.html").read_text()
    embedded = json.loads(re.search(r'<script type="application/json" id="[^"]*">(.*?)</script>', page, re.S).group(1))
    row = next(r for r in embedded["editors"] if r["variant"] == editor["variant"])
    missing = [k for k in ("name", "purpose", "documentExample") if row.get(k) != editor.get(k)]
    print(editor["variant"], "embedded fields differing:", missing, "current:", embedded["current"], "title ok:", embedded["title"] == declared["title"], "picture used:", editor["picture"].split(".")[0] in page)
receipt = (site / "semio-site.json").read_text() if (site / "semio-site.json").exists() else ""
print("icon published:", (site / "site" / "icon.svg").exists(), "engine packages:", {e: any(e in str(p) for p in site.rglob("*.wasm*")) or e in receipt for e in declared["engines"]})
print("gzipped cores:", len(list(site.rglob("*.core*.wasm.gz.bin"))), "parts:", len(list((site / "semio-parts").glob("*"))))
PY
echo "bundle files naming the library refusal of the folder store: $(grep -rl 'keeps its documents in the browser library, not in the folder store' $S/site-f5/assets | wc -l)"
