#!/bin/zsh
# ⏳️ Waits until port 6022 listens (dev build ready), then runs the retry gate with the given cargo test args at parallelism 1.
T=${0:A:h}
until lsof -iTCP:6022 -sTCP:LISTEN >/dev/null 2>&1; do sleep 15; done
P3D_PARALLELISM=1 "$T/p3d-repo-retry.sh" "$@"
