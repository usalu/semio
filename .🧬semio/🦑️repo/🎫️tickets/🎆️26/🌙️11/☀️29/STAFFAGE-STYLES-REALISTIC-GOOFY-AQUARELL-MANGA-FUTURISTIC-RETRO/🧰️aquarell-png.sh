#!/bin/sh
# 🖼️ Rasterises an SVG to PNG beside it with the system Quick Look renderer (no rsvg-convert on this machine): sh 🧰️aquarell-png.sh <file.svg> [size]
qlmanage -t -s "${2:-1800}" -o "$(dirname "$1")" "$1" >/dev/null 2>&1
