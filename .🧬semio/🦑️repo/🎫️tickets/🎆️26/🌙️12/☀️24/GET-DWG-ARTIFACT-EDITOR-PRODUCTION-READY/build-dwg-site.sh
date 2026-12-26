#!/bin/bash
# 🖊️ From a source cut to a checked static site of the DWG editor. Usage: build-dwg-site.sh [first step]
# Every finished step is marked and skipped on the next run; the run stops at the first failing step and prints its error.
#   SOURCE_CUT  digest of the retained source cut the dev server built (launch-dwg-cut.sh): the site copies exactly those sources
#               (empty: the live tree)
#   DWG_SOURCE  folder of a tree whose DWG artifact replaces the copied one
#   DRY_RUN=1   print the plan, check the declaration against the sources and change nothing
# The shipped components are the ones the variant declares in its contribution schema (`components`).
#   APP         source cut (default /private/tmp/dwg-app), OUT site folder (default /private/tmp/dwg-site)
#   PROFILE     release (default) or prototype
set -u -o pipefail
TICKET="$(cd "$(dirname "$0")" && pwd)"
LIVE="${TICKET%/.🧬semio/*}"
APP="${APP:-/private/tmp/dwg-app}"
OUT="${OUT:-/private/tmp/dwg-site}"
PROFILE="${PROFILE:-release}"
VARIANT=stdio-dwg-ac1024
DWG="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg"
LOGS="$TICKET/🗑️generated/build-dwg-site"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_WASM_OPT=0 S_DATA_DIR=/semio SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off
FROM="${1:-}"

step() {
  local name="$1"; shift
  [ -n "${DRY_RUN:-}" ] && { echo "would $name: $(type "$name" 2>/dev/null | head -1)"; return 0; }
  [ "$FROM" = "$name" ] && { rm -f "$LOGS/$name.done"; FROM=""; }
  if [ -f "$LOGS/$name.done" ]; then echo "skip  $name"; return 0; fi
  echo "start $name $(date '+%H:%M:%S')" | tee -a "$LOGS/times.txt"
  local began=$SECONDS
  if "$@" >"$LOGS/$name.log" 2>&1; then
    echo "done  $name $((SECONDS - began)) s" | tee -a "$LOGS/times.txt"; touch "$LOGS/$name.done"
  else
    echo "FAIL  $name $((SECONDS - began)) s, log: $LOGS/$name.log" | tee -a "$LOGS/times.txt"
    grep -nE "^error|error\[|Error:|FAILED|refused" "$LOGS/$name.log" | head -20
    tail -15 "$LOGS/$name.log"; exit 1
  fi
}

preflight() {
  local free; free=$(df -g /private/tmp | awk 'END{print $4}')
  echo "free: ${free} GB"
  # A fresh checkout's first graph creates its own "dependencies" cache image, which refuses below 27,890 MiB free.
  [ "$free" -ge 36 ] || { echo "error: less than 36 GB free (27.9 GB for the cut's cache image, 8 GB must stay free)"; return 1; }
}

# Copy-on-write clone of the shared source cut (or the live tree) without caches, history, tickets and generated output.
source_root() {
  [ -n "${SOURCE_CUT:-}" ] || { echo "$LIVE"; return; }
  local root
  for root in "$HOME"/.l/*/c/"$SOURCE_CUT"*; do [ -d "$root" ] && { echo "$root"; return; }; done
  echo "error: no retained source cut $SOURCE_CUT" >&2; return 1
}
cut() {
  mkdir -p "$APP" || return 1
  [ -f "$APP/.dwg-cut" ] || [ -z "$(ls -A "$APP")" ] || { echo "error: $APP exists and is not a cut of this script"; return 1; }
  touch "$APP/.dwg-cut"
  local name source
  source=$(source_root) || return 1
  echo "sources: $source"
  while IFS= read -r name; do
    case "$name" in _*|.git|.cache|.attempts|.nx|.boot-recovery-guards|.🧬semio|w|🗑️generated|fill.jsonl|--help) continue ;; esac
    rm -rf "${APP:?}/$name" && cp -c -R "$source/$name" "$APP/$name" && chmod -R u+w "$APP/$name" || return 1
  done < <(ls -A "$source")
  mkdir -p "$APP/.🧬semio/🦑️repo"
  while IFS= read -r name; do
    case "$name" in 🎫️tickets|🎆️26|⚡️cache|🏡️resident-fence) continue ;; esac
    rm -rf "${APP:?}/.🧬semio/🦑️repo/$name" && cp -c -R "$LIVE/.🧬semio/🦑️repo/$name" "$APP/.🧬semio/🦑️repo/$name" || return 1
  done < <(ls -A "$LIVE/.🧬semio/🦑️repo")
  if [ -n "${DWG_SOURCE:-}" ]; then rm -rf "${APP:?}/$DWG" && cp -c -R "$DWG_SOURCE/$DWG" "$APP/$DWG" || return 1; fi
  # An empty repository of its own, so that the tools find a checkout root; nothing is ever committed.
  mkdir -p "$APP/.git/objects" "$APP/.git/refs/heads" && echo "ref: refs/heads/main" > "$APP/.git/HEAD" && printf '[core]\n\trepositoryformatversion = 0\n\tbare = false\n' > "$APP/.git/config"
}

# The clone of the managed node_modules link still points into the live tree: give the cut its own node_modules and links,
# and its own `repo` launcher (a launcher accepts only the checkout it was built for), without touching the installed one.
relink() {
  local store link target
  if [ -L "$APP/node_modules" ]; then
    store=$(readlink "$APP/node_modules"); rm "$APP/node_modules" && cp -c -R "$store" "$APP/node_modules" && chmod -R u+w "$APP/node_modules" || return 1
  fi
  while IFS= read -r link; do
    target=$(readlink "$link")
    case "$target" in
      "$LIVE"/.cache/*/node_modules*) target="$APP/node_modules${target#*/node_modules}" ;;
      "$LIVE"/*) target="$APP${target#"$LIVE"}" ;;
      *) continue ;;
    esac
    chmod u+w "$(dirname "$link")" && rm "$link" && ln -s "$target" "$link" || return 1
  done < <(find "$APP" -path "$APP/.cache" -prune -o -type l -lname "$LIVE/*" -print)
}
launcher() {
  local bun; bun=$(ls "$LIVE"/.cache/b/t/m/bun/*/bun | head -1)
  mkdir -p "$APP/.cache/launcher" && SEMIO_WORKSPACE_ROOT="$APP" "$bun" "$APP/🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🟨️.mjs" "$APP/.cache/launcher"
}
overlay() { repo "$TICKET/site/overlay.ts" "$APP"; }
in_app() { (cd "$APP" && PATH="$APP/.cache/launcher:$PATH" SEMIO_WORKSPACE_ROOT="$APP" "$@"); }
graph() { in_app repo graph --graph-policy=fresh >/dev/null; }
# A release bundle verifies the committed descriptors: write those of the declared components in the copy.
describe() {
  local ids bun; bun=$(ls "$LIVE"/.cache/b/t/m/bun/*/bun | head -1); ids=$("$bun" -e 'console.log(JSON.parse(require("node:fs").readFileSync(process.argv[1],"utf8")).components.plugins.map(p=>p.pluginId).join(" "))' "$LIVE/✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧬️schema/🔣️.json") || return 1
  in_app repo "$APP/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts" components describe $ids --profile "$PROFILE"
}
# Session files, component, transpile, renderer engines, fonts and the bundle: one graph target, cached per task.
bundle() { in_app env SEMIO_BUILD_MODE="$PROFILE" repo run "@semio-tech/framework-os-dev:build-$VARIANT-react-$PROFILE"; }

pack() {
  local dist
  dist=$(find "$APP/.cache/b/p/m/vite/$PROFILE" "$APP/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/$PROFILE" -maxdepth 3 -name index.html -newer "$LOGS/graph.done" 2>/dev/null | head -1)
  [ -n "$dist" ] || { echo "error: no new distribution with index.html"; return 1; }
  dist=$(dirname "$dist"); echo "distribution: $dist"
  rm -rf "$OUT"
  repo "$TICKET/site/pack.ts" "$dist" "$OUT" --site "$LIVE/✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🌐️site/🔣️.json" --license "$APP/LICENSE.md" --modules "$APP/node_modules" \
    --packages react,react-dom,three,@react-three/fiber --notice-file "$APP/🧰️framework/🔨️modules/🖼️assets/📃️list/⚖️licenses.csv"
}

check() {
  local mail; mail=$(git -C "$LIVE" config user.email | cut -d@ -f1)
  repo "$TICKET/site/check.ts" "$OUT" --forbid "$USER" --forbid "$mail"
}

if [ -n "${DRY_RUN:-}" ]; then dry=$(source_root) && repo "$TICKET/site/overlay.ts" "$dry" --check || exit 1; else mkdir -p "$LOGS"; fi
step preflight preflight
step cut cut
step relink relink
step launcher launcher
step overlay overlay
step graph graph
step describe describe
step bundle bundle
step pack pack
step check check
echo "site folder: $OUT (serve: repo $TICKET/site/serve.ts $OUT 8799)"
