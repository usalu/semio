#!/bin/zsh
# ⏳️ Waits 10 minutes after a capacity refusal, then reruns the retry gate once with the given cargo test args at parallelism 1.
T=${0:A:h}
sleep 600
P3D_PARALLELISM=1 "$T/p3d-repo-retry.sh" "$@"
