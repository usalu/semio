#!/bin/sh
# 📥️ Locked fetch of every manifest the generation3d chain compiles, through the repo cargo ingress.
cd "$(dirname "$0")/../../../../../../.."
OS="🧰️framework/🛍️products/💻️os/🔨️modules"
for m in "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust" "$OS/♾️infinite/📦️packages/🦀️rust" "$OS/🔌️plugin/🖨️describe/🛠️emitter/📦️packages/🦀️rust" "$OS/🔌️plugin/🖨️describe/📦️packages/🦀️rust" "🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust" "$OS/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile"; do
  echo "[fetch] $m"; repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path "$m/Cargo.toml" 2>&1 | tail -3 | cut -c1-300; echo "[fetch] rc=$?"
done
echo "[fetch] done"
