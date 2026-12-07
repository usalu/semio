#!/bin/bash
set -euo pipefail

case "$1" in seed|install) ;; *) exit 2 ;; esac
resume=${2:-}
frozen=${3:-}
compiler_memory=${4:-}
. /etc/os-release
test "$VERSION_ID" = 24.04
test "$(id -un)" = vscode
test "$(uname -m)" = aarch64
export PATH=/usr/local/bin:/usr/bin:/bin
! command -v go
test "$(node --version)" = v24.15.0

export HOME=/home/vscode CARGO_HOME=/home/vscode/.cargo RUSTUP_HOME=/home/vscode/.rustup
export PATH="$CARGO_HOME/bin:$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin"
export SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT="$PWD" DEVCONTAINER=true
export RUSTUP_INIT_SKIP_PATH_CHECK=yes
mkdir -p "$HOME/.local/bin"
modules='🧰️framework/🛍️products/🦑️repo/🔨️modules'
bootstrap="$modules/🚀️launcher/📥️install/🐚️.sh"
verify="$modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs"
stage="$HOME/.local/share/semio/launcher/bin"
public="$HOME/.local/bin/repo"
if test -z "$resume"; then
  ! command -v repo
  bash "$bootstrap" "$stage"
  ln -s "$stage/repo" "$public"
else
  printf '%s  %s\n' "$resume" "$stage/repo" | sha256sum --check --status
  if test -L "$public"; then
    test "$(readlink "$public")" = "$stage/repo"
    if test -n "$frozen" || test -f /cold-release; then
      node --input-type=module -e 'const {prepareBootstrapWorkspaceV1}=await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🔗️workspace.mjs"); prepareBootstrapWorkspaceV1(process.cwd(),()=>{});'
    fi
  else
    test "$(node "$verify" "$stage/repo")" = "$public"
    echo SEMIO_LINUX_PRISTINE_RESUMED_PUBLICATION
  fi
fi
"$stage/repo" --semio-seed-probe
sha256sum "$stage/repo"
echo SEMIO_LINUX_PRISTINE_SEED_PASS
if test "$1" = install && test -f /cold-release; then
  export SEMIO_REPO_PROFILE=1
  if test -n "$compiler_memory"; then
    repo capacity run --memory="$compiler_memory" --cpu=1 -- repo --lang=en run repo-mcp:build:release --parallel=1
  else
    repo --lang=en run repo-mcp:build:release --parallel=1
  fi
  exit 0
fi
if test "$1" = install; then
  export SEMIO_SOURCE_SNAPSHOT_MODE=digest SEMIO_REPO_PROFILE=1
  if test -L "$public"; then
    repo capacity status --json > "$HOME/capacity-before.json"
    node -e 'const data=require(process.env.HOME+"/capacity-before.json"); console.log(JSON.stringify({linuxCapacity:data.host,headroomMegabytes:data.evaluation?.headroomMegabytes}));'
    if test -n "$compiler_memory"; then
      export CARGO_BUILD_JOBS=1
      export CARGO_ENCODED_RUSTFLAGS=$'-Z\x1fthreads=1\x1f-C\x1flinker-features=+lld\x1f-C\x1flink-self-contained=+linker\x1f-Z\x1funstable-options'
      repo capacity run --memory="$compiler_memory" --cpu=1 -- repo run repo-mcp:install --parallel=1
    else
      repo run repo-mcp:install --parallel=1
    fi
  fi
  selected=$(node "$verify" "$stage/repo")
  test "$selected" = "$public"
  expected=$(node -e 'const fs=require("node:fs"),base=process.env.HOME+"/.local/share/semio/repo",generation=JSON.parse(fs.readFileSync(base+"/current.json")).generation,pair=base+"/g/"+generation,receipt=JSON.parse(fs.readFileSync(pair+"/pair.json"));if(receipt.backend!==null||fs.existsSync(pair+"/repo-build")||!/^[a-f0-9]{64}$/.test(receipt.frontend))process.exit(1);console.error("Managed native generation",generation);console.log(receipt.frontend);')
  printf '%s  %s\n' "$expected" "$selected" | sha256sum --check --status
  sha256sum "$selected"
  "$selected" --version
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"linux-pristine","version":"1"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' | "$selected" mcp --repo "$PWD" > "$HOME/stdio.json"
  node -e '
    const assert=require("node:assert/strict"), fs=require("node:fs");
    const frames=fs.readFileSync(process.env.HOME+"/stdio.json","utf8").trim().split("\n").map(line=>JSON.parse(line));
    const initialized=frames.find(frame=>frame.id===1);
    assert.equal(initialized?.result?.protocolVersion,"2025-11-25");
    const listed=frames.find(frame=>frame.id===2);
    assert.equal(listed?.result?.tools?.length,64);
    assert.equal(typeof listed.result.nextCursor,"string");
    assert(listed.result.tools.some(tool=>tool.name==="capacity_status"));
    console.log("Managed MCP initialized; initial tools page:",listed.result.tools.length);
  '
  echo SEMIO_LINUX_PRISTINE_INSTALL_PASS
  ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE"
  if test -r "$ticket/verify-linux-limits.sh" && test -r "$ticket/limits-probe-paths"; then
    /bin/sh "$ticket/verify-linux-limits.sh" "$selected" "$PWD" "$ticket/limits-probe-paths" ||
      printf 'SEMIO_LINUX_PRISTINE_LIMITS_FAILED %s\n' "$?"
  elif test -n "$frozen" && test -r /cold-limits && test -r /cold-limits-paths; then
    /bin/sh /cold-limits "$selected" "$PWD" /cold-limits-paths ||
      printf 'SEMIO_LINUX_PRISTINE_LIMITS_FAILED %s\n' "$?"
  fi
fi
