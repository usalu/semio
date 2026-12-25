#!/bin/sh
# 📥️ First part of the combined compile turn: waits for the turn marker, applies the glTF reader to ~/.rb/rm and compiles reader, generation3d and the model import. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
mark="$ticket/🗑️generated/turn-tools"
until [ -e "$mark" ]; do sleep 2; done
export SEMIO_TICKET_BUILD_LOCKED=1 LC_ALL=en_US.UTF-8
echo "turn $(date +%T)"
/usr/bin/rsync -a --checksum "$HOME/.rb/work/tools-gltf/rm/" "$HOME/.rb/rm/" || exit 3
sh "$ticket/🐍️tools-import-build.sh" gltf
echo "gltf part done $(date +%T)"
sh "$ticket/🐍️tools-import-build.sh" remodel
echo "import part done $(date +%T)"
