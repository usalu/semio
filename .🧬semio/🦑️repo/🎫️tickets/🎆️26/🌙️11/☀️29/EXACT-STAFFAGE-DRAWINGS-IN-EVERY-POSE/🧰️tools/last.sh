#!/bin/zsh
# 🏁️ The end of the lane, one request after the other: the chain of the bamboo, its matrix and `🧊️model-catalog`, then the suites that read the shared code (`suites.sh`): the new and the touched cases together, `🧊️three-views`, `🧊️model-exports`, `🧊️model-digests` and the whole `🧊️catalog-silhouette`. last.sh
source "${0:A:h}/env.sh"
zsh "$X/q.sh" 2000 14000 chain-bamboo chain.sh bamboo-clump
zsh "$X/drive.sh" bamboo-clump
zsh "$X/q.sh" 1500 7200 suites-small suites.sh "🧊️body-shape" "🔺️polygon-union" "🧊️loft-shape" "🧬️schema-conformance" "🧊️chain-state" "🪞️representation-copied" "🧊️depth-order" "🧊️solid-placements" "🧊️model-silhouette" "✅️asset-validation"
zsh "$X/q.sh" 2700 7200 suite-three-views suites.sh "🧊️three-views"
zsh "$X/q.sh" 1500 7200 suite-model suites.sh "🧊️model-exports" "🧊️model-digests"
zsh "$X/q.sh" 2700 16000 suite-catalog-silhouette suites.sh "🧊️catalog-silhouette"
