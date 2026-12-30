#!/bin/sh
# 🏗️ Builds the site into its own folder and serves it, without touching a build under test: new-site.sh <name> <port>
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; cd "$T/../../../../../../.." || exit 1; G="$T/🗑️generated"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea" SEMIO_LANGUAGE=en BUN_JSC_forceRAMSize="${SITE_RAM:-1400000000}" PDF_SITE_NAME="$1"
"$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" --smol "$T/build-pdf-site.ts" build prototype --stale > "$G/$1-build.log" 2>&1 || { echo "BUILD FAILED"; grep -av '^\.\./' "$G/$1-build.log" | tail -14 | cut -c1-400; exit 1; }
for old in $(lsof -tiTCP:"$2" -sTCP:LISTEN); do
  case "$(lsof -a -p "$old" -d cwd -Fn | sed -n 's/^n//p')" in */"$1") ;; *) echo "REFUSED: port $2 serves another folder"; exit 4 ;; esac
  kill "$old"
done
(cd "$G/$1" && nohup python3 -m http.server "$2" --bind 127.0.0.1 >/dev/null 2>&1 &); sleep 2
curl -s -o /dev/null -w "$1 on $2: %{http_code}\n" "http://127.0.0.1:$2/"; tail -1 "$G/$1-build.log" | cut -c1-120
