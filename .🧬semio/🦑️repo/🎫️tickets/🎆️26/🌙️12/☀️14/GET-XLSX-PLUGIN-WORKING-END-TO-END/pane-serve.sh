#!/bin/zsh
# 🛰️ Serves an already booted XLSX pane under one host capacity grant, so that the memory warden keeps the server. Usage: zsh pane-serve.sh <env file>   (the file exports the variables of xlsx-pane-boot.sh)
T=${0:A:h}
source "$1"
if [ "${NATIVE:-0}" = 1 ]; then FOREGROUND=1 SERVE_ONLY=1 exec zsh "$T/xlsx-pane-boot.sh"; fi
FOREGROUND=1 SERVE_ONLY=1 exec repo --language=en capacity run --memory=${MEMORY_MB:-2048} -- zsh "$T/xlsx-pane-boot.sh"
