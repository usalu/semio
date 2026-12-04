#!/bin/bash
set -euo pipefail

if [[ ${1:-} == guest-root ]]; then
  shutdown_guest() {
    local status=$?
    if [[ $status != 0 ]]; then printf 'SEMIO_LINUX_PRISTINE_FAILED %s\n' "$status"; fi
    sync
    exec /cold-runtime/ld-musl.so.1 /cold-runtime/busybox poweroff -f
  }
  trap shutdown_guest EXIT
  test "$(findmnt --noheadings --output FSTYPE --target /)" = ext4
  for option in $(</proc/cmdline); do
    [[ $option == semio.docker_size_gib=* ]] || continue
    size=${option#*=}
    [[ $size =~ ^[1-9][0-9]{1,2}$ ]]
    ((size >= 32 && size <= 128))
    if ((size > 32)); then
      read -r mounted_device < <(findmnt --noheadings --raw --output MAJ:MIN --target /)
      block_device=$(lsblk --nodeps --noheadings --raw --output MAJ:MIN /dev/vda)
      block_bytes=$(blockdev --getsize64 /dev/vda)
      printf 'SEMIO_LINUX_DOCKER_DISK root=%s device=%s bytes=%s\n' "$mounted_device" "$block_device" "$block_bytes"
      test -n "$mounted_device"
      test "$mounted_device" = "$block_device"
      test "$block_bytes" = "$((size * 1024 * 1024 * 1024))"
      resize2fs /dev/vda
      printf 'SEMIO_LINUX_DOCKER_EXT4_SIZE %s\n' "$(df -B1 --output=size / | tail -1 | tr -d ' ')"
    fi
  done
  echo SEMIO_LINUX_DOCKER_BOOT_ROOT_PASS
  /bin/bash /cold-docker
  exit 0
fi

activate() {
  local managed generation mode pin verifier selected inode first_inode source
  source=${1:-/cold-native}
  managed="$HOME/.local/share/semio/repo"
  generation=$(node -p 'require(process.argv[1]).generation' "$source/current.json")
  mode=$(node -p 'require(process.argv[1]).mode' "$source/current.json")
  pin=$(node -p 'require(process.argv[1]).frontend' "$source/pair.json")
  [[ $generation =~ ^[a-f0-9]{64}$ && $pin =~ ^[a-f0-9]{64}$ ]]
  node -e 'if(require(process.argv[1]).backend!==null)process.exit(1)' "$source/pair.json"
  printf '%s  %s\n' "$pin" "$source/repo" | sha256sum -c -
  verifier='🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs'
  local iteration
  for iteration in 1 2; do
    SEMIO_SCRIPT_PROCESS_INVOCATION=$(node -e 'console.log(JSON.stringify({version:1,policy:{version:1,owner:"repository:build",maximumElapsedMilliseconds:30000},capabilities:{},deadlineEpochMilliseconds:Date.now()+30000}))') "$source/repo" --semio-publish-installation "$pin" "$mode"
    selected=$(node "$verifier")
    test "$(node -p "require('$managed/current.json').generation")" = "$generation"
    cmp "$source/pair.json" "$managed/g/$generation/pair.json"
    test ! -e "$managed/g/$generation/repo-build"
    inode=$(stat -c '%i' "$selected")
    if [[ $iteration == 2 ]]; then test "$inode" = "$first_inode"; fi
    first_inode=$inode
  done
  test "$selected" = "$HOME/.local/bin/repo"
  test "$(command -v repo)" = "$selected"
}

if [[ ${1:-} == activate ]]; then
  activate "${2:-/cold-native}"
  exit 0
fi

if [[ ${1:-} == rooted ]]; then
  test "$(id -un)" = vscode
  SEMIO_TEST_ARTIFACT_DIR=$(mktemp -d /tmp/semio-rooted.XXXXXX) /cold-native/rooted-probe --test-threads=2 --nocapture
  echo SEMIO_LINUX_ROOTED_PHYSICAL_PASS
  exit 0
fi

if [[ ${1:-} == inside ]]; then
  . /etc/os-release
  test "$VERSION_ID" = 24.04
  test "$(uname -m)" = aarch64
  test "$(id -un)" = vscode
  test "$PWD" = /workspaces/semio
  test "$DEVCONTAINER" = true
  test "$(node --version)" = v24.15.0
  test "$LANG" = en_US.UTF-8
  if command -v go || command -v repo; then exit 1; fi
  node --input-type=module -e '
    import {readFileSync} from "node:fs";
    import {spawnSync} from "node:child_process";
    const config=JSON.parse(readFileSync(".devcontainer/devcontainer.json","utf8"));
    const [program,...argv]=config.onCreateCommand;
    const child=spawnSync(program,argv,{stdio:"inherit"});
    if(child.error)throw child.error;
    process.exit(child.status??1);
  '
  test -w .cache
  test -w .🧬semio/🦑️repo/⚡️cache
  activate
  repo --help >/dev/null
  test "$(repo tools exec --light bun -- -e 'process.stdout.write(Bun.version)')" = 1.4.2
  repo --version
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"compose-proof","version":"1"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' | repo mcp > /tmp/stdio.json
  node -e '
    const fs=require("node:fs"),assert=require("node:assert/strict");
    const frames=fs.readFileSync("/tmp/stdio.json","utf8").trim().split("\n").map(line=>JSON.parse(line));
    assert.equal(frames.find(frame=>frame.id===1)?.result?.protocolVersion,"2025-11-25");
    const page=frames.find(frame=>frame.id===2)?.result;
    assert.equal(page.tools.length,64);
    assert.equal(typeof page.nextCursor,"string");
  '
  if [[ -x /cold-native/rooted-probe ]]; then
    /bin/bash /cold-docker rooted
  fi
  echo SEMIO_LINUX_PRISTINE_DOCKER_PASS
  exit 0
fi

export DEBIAN_FRONTEND=noninteractive
cd /workspaces/semio
if [[ -x /cold-native/rooted-probe ]]; then
  runuser -u vscode -- /bin/bash /cold-docker rooted
fi
sed -i 's|http://ports.ubuntu.com/ubuntu-ports/|https://ports.ubuntu.com/ubuntu-ports/|' /etc/apt/sources.list.d/ubuntu.sources
apt-get update -o Acquire::Retries=2 --error-on=any
apt-get install -y --no-install-recommends docker.io docker-compose-v2 docker-buildx kmod
apt-get clean
modprobe -a nf_tables nft_chain_nat nft_compat ip_tables iptable_nat ip6_tables ip6table_nat
iptables -t nat -S >/dev/null
iptables-legacy -t nat -S >/dev/null
mkdir -p .🧬semio/🦑️repo/⚡️cache
dockerd >/tmp/semio-dockerd.log 2>&1 &
daemon=$!
trap 'kill -TERM "$daemon" 2>/dev/null || true; wait "$daemon" || true' EXIT
ready=false
for wait_count in {1..30}; do
  if docker info >/dev/null 2>&1; then ready=true; break; fi
  if ! kill -0 "$daemon" 2>/dev/null; then break; fi
  sleep 1
done
if [[ $ready == false ]]; then tail -35 /tmp/semio-dockerd.log; exit 1; fi
docker version --format '{{.Server.Version}}'
docker compose version
if [[ -f /cold-devcontainer.tgz ]]; then
  /bin/bash /cold-declared
  exit 0
fi
compose=(docker compose --ansi never --progress plain --project-name semio-native-proof --file .devcontainer/docker-compose.yml)
"${compose[@]}" config --quiet
"${compose[@]}" build semio
docker image inspect semio-native-proof-semio --format 'Declared devcontainer image {{.Id}} ({{.Architecture}})'
"${compose[@]}" run --rm --no-deps -T --volume /cold-native:/cold-native:ro \
  --volume /cold-docker:/cold-docker:ro \
  --volume semio-native-proof-cache:/workspaces/semio/.cache \
  --volume semio-native-proof-tools:/workspaces/semio/.🧬semio/🦑️repo/⚡️cache \
  -e SEMIO_LANGUAGE=en semio /bin/bash /cold-docker inside
