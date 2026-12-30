#!/bin/bash
# 🚦️ Replaced: previews and checks go through render.sh; everything else heavy asks for a capacity grant here.
T="$(cd "$(dirname "$0")" && pwd)"; shift
case "$*" in
  *🖨️preview/🟦️.ts*) while [ $# -gt 0 ]; do case "$1" in *🖨️preview/🟦️.ts) shift; break;; esac; shift; done; exec "$T/render.sh" preview "$@";;
  *season/🩺️check/🟦️.ts*) while [ $# -gt 0 ]; do case "$1" in *🩺️check/🟦️.ts) shift; break;; esac; shift; done; exec "$T/render.sh" check "$@";;
  *) exec repo capacity run --memory=1200 -- "$@";;
esac
