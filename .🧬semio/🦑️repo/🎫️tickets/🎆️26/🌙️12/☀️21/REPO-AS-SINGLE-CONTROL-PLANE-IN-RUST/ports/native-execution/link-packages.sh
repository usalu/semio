#!/bin/sh
# 🔗️ Gives a copy of the checkout its packages without an install: workspace links point into the copy, external packages at those of the source.
# usage: link-packages.sh <source checkout> <copy>
set -eu
[ $# -eq 2 ] || { echo "usage: $0 <source> <copy>" >&2; exit 2; }
source=$(cd "$1" && pwd -P) copy=$(cd "$2" && pwd -P)
[ "$source" != "$copy" ] && [ ! -e "$copy/node_modules" ] || { echo "not a copy without node_modules: $copy" >&2; exit 2; }
mkdir "$copy/node_modules"
link() {
    if [ -L "$1" ]; then
        target=$(readlink "$1")
        case $target in "$source"/*) target=$copy${target#"$source"} ;; /*) ;; *) cp -P "$1" "$2"; return ;; esac
        ln -s "$target" "$2"
    else ln -s "$1" "$2"; fi
}
for entry in "$source"/node_modules/* "$source"/node_modules/.bin; do
    [ -e "$entry" ] || continue
    name=${entry##*/}
    case $name in
        @*) mkdir "$copy/node_modules/$name"; for child in "$entry"/*; do link "$child" "$copy/node_modules/$name/${child##*/}"; done ;;
        *) link "$entry" "$copy/node_modules/$name" ;;
    esac
done
