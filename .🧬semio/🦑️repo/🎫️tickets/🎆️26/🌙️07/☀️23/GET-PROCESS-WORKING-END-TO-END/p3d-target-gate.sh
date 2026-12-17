#!/bin/zsh
# 🧪️ Selected-target gate on the shared store: delegates to p3d-repo-gate.sh (`repo cargo --store=shared --configuration=prototype`), never a private target dir. Log: 🗑️generated/p3d-repo.txt
exec "${0:A:h}/p3d-repo-gate.sh" "$@"
