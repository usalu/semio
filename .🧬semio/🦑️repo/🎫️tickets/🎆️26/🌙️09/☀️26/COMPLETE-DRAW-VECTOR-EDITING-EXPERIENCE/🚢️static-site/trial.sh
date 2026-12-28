#!/bin/zsh
# 🧪️ The fast loop: rebuild the page of the trial from a source copy and serve it on :6065, without cargo, a cut or `repo`.
# First time: trial.sh setup <source-tree>   (clone the sources, link packages into the clone, copy the cut's products)
# Then:       trial.sh build [<changed-file> …]   (repo-relative files are copied from the live tree into the clone first)
#             trial.sh serve
set -e
ticket=${0:A:h}/..; live=${ticket:A}; while [[ ! -f $live/📜️script.ts ]]; do live=${live:h}; done
work=${SEMIO_TRIAL_WORK:-/private/tmp/semio-draw-trial}; clone=$work/w
cut=$(ls -d $live/.cache/b/p/m/c/${SEMIO_TRIAL_CUT:-72668c2172641810}*)
bun=(/Users/*/Library/Caches/semio/runtimes/bun/*/bun(N[1]))
case $1 in
  setup)
    mkdir -p $work; cp -Rc "$2" $clone; chmod -R u+w $clone
    mkdir -p $clone/.cache/b/p/m/vite-cache; cp -Rc $cut/browser $cut/infinite $clone/.cache/b/p/m/
    python3 -I - $live $clone <<'PY'
import json,os,pathlib,shutil,sys
live,clone=sys.argv[1]+"/",sys.argv[2]
ticket=live+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE"
dev="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
for name in [f"🚚️distribution/{n}" for n in ("🏷️release","🗜️payload","🪣️fill","📴️offline","🚀️boot")]+["📜️notices"]:
    source,target=os.path.join(live,dev,name),os.path.join(clone,dev,name)
    if os.path.exists(source) and not os.path.exists(target): shutil.copytree(source,target)
for edit in json.load(open(ticket+"/🧾️edits/static-site.json"))["edits"]:
    path=pathlib.Path(clone,edit["file"]); text=path.read_bytes().decode(); find,new=edit["find"],edit["replace"]
    if "\r\n" in text: find,new=(part.replace("\r\n","\n").replace("\n","\r\n") for part in (find,new))
    if new not in text and text.count(find)==1: path.write_bytes(text.replace(find,new).encode())
skip=pathlib.Path(clone,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts")
text=skip.read_text(); old="    const stat = await lstat(manifestPath);"
if old in text: skip.write_text(text.replace(old,'    const stat = await lstat(manifestPath).catch(() => undefined);\n    if (!stat) { console.warn(`[trial] product not in this cut, skipped: ${source.root}`); continue; }'))
def mirror(source,target):
    os.makedirs(target,exist_ok=True)
    for name in os.listdir(source):
        entry,out=os.path.join(source,name),os.path.join(target,name)
        if os.path.islink(entry):
            link=os.readlink(entry)
            if link.startswith(live) and "/.cache/" not in link: link=os.path.join(clone,link[len(live):])
            elif not os.path.isabs(link): link=os.path.normpath(os.path.join(source,link))
            os.symlink(link,out)
        elif name.startswith("@") and os.path.isdir(entry): mirror(entry,out)
        else: os.symlink(entry,out)
for relative in ("node_modules","✏️s/node_modules"):
    path=os.path.join(clone,relative)
    if os.path.islink(path):
        source=os.path.realpath(path); os.remove(path); mirror(source,path)
PY
    cp ${0:A:h}/trial.vite.config.ts $clone/ ;;
  build)
    shift; for file in "$@"; do mkdir -p "$clone/${file:h}"; cp "$live/$file" "$clone/$file"; done
    cp ${0:A:h}/trial.vite.config.ts $clone/; cd $clone
    rm -rf trial-dist
    SEMIO_PLUGIN=draw SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_VITE_CACHE_DIRECTORY=$clone/.cache/b/p/m/vite-cache \
      perl -e 'alarm 1500; exec @ARGV' $bun --bun node_modules/vite/bin/vite.js build --config trial.vite.config.ts --mode prototype 2>&1 | tee $work/vite.log || true
    grep -q "✓ built" $work/vite.log || { print "vite build failed, see $work/vite.log"; exit 1 }
    out=${SEMIO_TRIAL_OUT:-$ticket/🗑️generated/trial}; mkdir -p $out/🖼️assets; cp -R trial-dist/. $out/
    cp -R "$live/🧰️framework/🔨️modules/🖼️assets/👆️cursor" $out/🖼️assets/
    python3 -I - $out <<'PY'
import pathlib,re,sys
for page in pathlib.Path(sys.argv[1]).glob("*.html"):
    text=page.read_text()
    page.write_text(re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \} from "/@react-refresh";.*?</script>',"",text,flags=re.S))
PY
    ;;
  serve)
    exec node ${0:A:h}/serve6065.mjs ${SEMIO_TRIAL_OUT:-$ticket/🗑️generated/trial} $work/port ;;
  *) print "usage: trial.sh setup <source-tree> | build [changed-file …] | serve"; exit 2 ;;
esac
