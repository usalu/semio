#!/bin/zsh
# 📤️ Copies a checked site into a Pages folder, keeping `.git`, `CNAME` and `README.md`. A dry run unless `--apply` is given. Never commits.
# usage: place.sh <site-folder-of-release.sh> <target-folder> [--apply]
set -e -u -o pipefail
here=${0:A:h}
(( $# == 2 || $# == 3 )) && [[ ${3:---apply} == --apply ]] || { print -u2 "usage: place.sh <site-folder> <target-folder> [--apply]"; exit 2 }
site=${1:A}; target=${2:A}; record=$site.release
[[ -f $record ]] || { print -u2 "$site was not produced by a green release.sh run"; exit 1 }
(cd $site && find . -type f ! -path './.git/*' -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256) | diff - $record > /dev/null || { print -u2 "$site changed since its checks"; exit 1 }
kind=$(node -e 'console.log(require(process.argv[1]).kind)' $site/semio-release.json)
if [[ $kind == release ]]; then print "[place] kind: RELEASE"; else print "[place] kind: PREVIEW (the page says that drawings made here may not open in later versions)"; fi
[[ -d $target && -f $target/CNAME ]] || { print -u2 "$target is not a Pages folder with a CNAME"; exit 1 }
if (( $# == 3 )); then node $here/export.mjs $site $target; else node $here/export.mjs $site $target --dry-run; print "[place] dry run, nothing written; repeat with --apply"; fi
