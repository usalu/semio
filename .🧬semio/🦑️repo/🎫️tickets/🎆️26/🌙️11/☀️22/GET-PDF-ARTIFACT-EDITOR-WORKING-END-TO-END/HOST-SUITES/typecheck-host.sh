#!/bin/sh
# 🔎️ Typechecks the files of host-fault-effect.patch once it has landed: sh ../gate-run.sh ts-typecheck-host sh HOST-SUITES/typecheck-host.sh
export LC_ALL=en_US.UTF-8
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; cd "$T/../../../../../../../.." || exit 1
P="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
repo typecheck --local --no-importers -- "$P/🧵️turn-dispatch" "$P/🚚️handle-turn-drive" "$P/🧩️module-loader" "$P/📬️typed-result" "$P/🔁️turn-settle" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge" "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job"
