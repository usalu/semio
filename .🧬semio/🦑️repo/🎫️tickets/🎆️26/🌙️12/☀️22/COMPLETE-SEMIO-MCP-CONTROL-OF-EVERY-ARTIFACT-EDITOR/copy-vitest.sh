#!/bin/bash
# 🧫️ Runs React-shell Vitest files in the coherent source copy, where no module of another machine's unfinished change is missing: bash copy-vitest.sh <path below 🧱️elements or 🧪️tests> …
cd /Users/ueli/Documents/semio || exit 1
T="$PWD/$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; S="$PWD/.cache/native-mcp/src"
R="$S/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"
bun="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; C="$T/🗑️generated/shells/vitest"; mkdir -p "$C"
export SEMIO_LANGUAGE=en SEMIO_TEST_LEVEL="${SEMIO_TEST_LEVEL:-long}" SEMIO_INCLUDE_AGENT_BRIDGE=1
export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$R\",\"toolPath\":\"$S/node_modules/vitest/vitest.mjs\",\"runtime\":\"bun\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$C\",\"coverageDirectory\":\"$C/coverage\",\"budgetMs\":300000,\"maxWorkers\":4}"
config="$R/../../🧪️tests/🎚️config/ticket-files.ts"
cat > "$config" <<'EOF'
/** 🧫️ The package's own Vitest config with `include` set to the files named in SEMIO_FILES. */
import base from "./🟦️.ts";
export default async (environment: never) => {
  const config = await (typeof base === "function" ? (base as (value: never) => unknown)(environment) : base) as { test: Record<string, unknown> };
  return { ...config, test: { ...config.test, include: process.env.SEMIO_FILES!.split("\n"), includeSource: [] } };
};
EOF
export SEMIO_FILES="$(printf '%s\n' "$@")"
unset SEMIO_INCLUDE_AGENT_BRIDGE
cd "$R" && exec "$bun" "$S/node_modules/vitest/vitest.mjs" run --config "$config" --configLoader native
