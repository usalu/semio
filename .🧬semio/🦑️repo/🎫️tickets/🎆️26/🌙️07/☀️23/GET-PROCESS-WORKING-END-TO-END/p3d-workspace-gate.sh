#!/bin/zsh
# 🧪️ Whole Process3D workspace gate on the shared store (`repo cargo --store=shared --configuration=prototype`). Log: 🗑️generated/p3d-repo.txt
exec "${0:A:h}/p3d-repo-gate.sh" --workspace "$@"
