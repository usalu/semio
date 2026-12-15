#!/bin/zsh
# 🖼️ The three views of a person before and after as enlarged PNGs, under one capacity grant (MEMORY=<MB>, 700 by default): look.sh <id> <scale> <pose>… draws `before/<id>.json` and `landing/<id>.json` with `look.sh` of lane fable-print-refit (product preview, light-solid) into `$G/look/<id>/<before|after>/<scale>-<pose>-<viewpoint>.png`.
source "${0:A:h}/env.sh"
if [[ "${INSIDE:-}" != 1 ]]; then cd "$R" && INSIDE=1 exec repo capacity run --memory=${MEMORY:-700} --language=en -- zsh "$K/look.sh" "$@"; fi
a="$1"; sc="$2"; shift 2
zsh "${K:h}/🧰️fable-print-refit/look.sh" "$K/before/$a.json" "$a" "$G/look/$a/before" "$sc" "$@"
zsh "${K:h}/🧰️fable-print-refit/look.sh" "$K/landing/$a.json" "$a" "$G/look/$a/after" "$sc" "$@"
