#!/bin/sh
# 🖼️ Stands in for Chrome in styled-model-preview.ts: rasterises the contact sheet only and leaves the other pictures (all of them parts of the contact sheet) empty.
for word in "$@"; do case "$word" in --screenshot=*contact.png) exec "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" "$@";; --screenshot=*) : > "${word#--screenshot=}"; exit 0;; esac; done
