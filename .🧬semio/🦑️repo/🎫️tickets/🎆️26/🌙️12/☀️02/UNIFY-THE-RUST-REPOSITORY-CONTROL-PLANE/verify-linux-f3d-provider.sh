#!/bin/bash
set -euo pipefail

probe=$(dirname "$0")
checkout=/workspaces/semio
test "$(id -un)" = vscode
test "$(uname -m)" = aarch64
. /etc/os-release
test "$VERSION_CODENAME" = noble
cd "$checkout"

tree="$probe/tree"
module="$tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🔁️lifecycle"
mkdir -p "$module"
ln -s "$checkout/🧰️framework/🔨️modules" "$tree/🧰️framework/🔨️modules"
mv "$probe/lifecycle.ts" "$module/🟦️.ts"
mv "$probe/f3d-policy.json" "$module/📦️f3d-policy.json"

export SEMIO_LANGUAGE=en
repo tools exec --light bun -- -e '
  const {pathToFileURL}=await import("node:url");
  const source=await import(pathToFileURL(process.argv[1]).href);
  await source.installF3d(source.processLifecycleHost(),source.processLifecycleContext(process.argv[2]),AbortSignal.timeout(720000));
' "$module/🟦️.ts" "$checkout"

status=$(dpkg-query -W -f='${db:Status-Status} ${Architecture} ${Version}' f3d)
test "$status" = "installed arm64 2.2.1+dfsg-2build3"
printf 'SEMIO_DEVCONTAINER_F3D_PACKAGE %s\n' "$status"
f3d --version
echo SEMIO_DEVCONTAINER_LINUX_F3D_PROVIDER_PASS
