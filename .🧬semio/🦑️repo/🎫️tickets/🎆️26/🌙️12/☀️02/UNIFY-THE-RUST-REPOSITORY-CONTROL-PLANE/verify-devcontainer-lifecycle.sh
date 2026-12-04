#!/bin/bash
set -euo pipefail

export PATH=/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
work=/workspaces/semio
cd "$work"
isolation=$(mktemp -d /tmp/semio-devcontainer.XXXXXX)
tar --no-same-owner --no-same-permissions -xzf /cold-devcontainer.tgz -C "$isolation"
cli="$isolation/package/devcontainer.js"
test "$(node "$cli" --version)" = 0.91.0
export COMPOSE_PROJECT_NAME=semio-declared-lifecycle
config="$work/.devcontainer/devcontainer.json"
scope=(--workspace-folder "$work" --config "$config")
up_status=0
node "$cli" up "${scope[@]}" --log-level trace --update-remote-user-uid-default never --skip-post-create | tee "$isolation/container.json" || up_status=$?
if [[ $up_status != 0 ]]; then
  while read -r candidate; do
    [[ $candidate =~ ^[a-f0-9]{64}$ ]] || continue
    docker inspect --format 'state={{json .State}} path={{json .Config.WorkingDir}} mounts={{json .Mounts}}' "$candidate"
    docker logs --tail 60 "$candidate" 2>&1 || true
    docker exec --user 0:0 --workdir / "$candidate" /bin/sh -c "
      ls -ld / /workspaces /workspaces/semio
      grep -E ' /workspaces(/| )' /proc/self/mountinfo
    " || true
    process=$(docker inspect --format '{{.State.Pid}}' "$candidate")
    if [[ $process =~ ^[1-9][0-9]*$ ]]; then
      ls -ld "/proc/$process/root/workspaces" "/proc/$process/root/workspaces/semio" || true
      grep -E ' /workspaces(/| )' "/proc/$process/mountinfo" || true
    fi
  done < <(docker ps --all --no-trunc --quiet --filter "label=com.docker.compose.project=$COMPOSE_PROJECT_NAME" --filter "label=com.docker.compose.service=semio")
  if docker image inspect semio-native-proof-semio >/dev/null 2>&1; then
    base=$(docker run --rm --detach --volume "$work:$work" --entrypoint /bin/sleep semio-native-proof-semio infinity)
    echo "Base Compose image comparison"
    docker exec "$base" /bin/pwd || true
    docker exec --workdir / "$base" /bin/sh -c 'ls -ld /workspaces/semio' || true
    docker stop --time 2 "$base" >/dev/null
  fi
  exit "$up_status"
fi
container=$(node -e '
  const fs=require("node:fs"),log=fs.readFileSync(process.argv[1],"utf8");
  for(const line of log.trim().split("\n").reverse()){
    try {const row=JSON.parse(line);if(row.outcome==="success"&&/^[a-f0-9]{64}$/.test(row.containerId)){console.log(row.containerId);process.exit(0)}} catch {}
  }
  process.exit(1);
' "$isolation/container.json")
test "$(docker inspect --format '{{.State.Running}}' "$container")" = true
feature_image=$(docker inspect --format '{{.Image}}' "$container")
[[ $feature_image =~ ^sha256:[a-f0-9]{64}$ ]]
printf 'Declared feature image %s\n' "$feature_image"
if [[ ! -f /cold-replay-hooks ]]; then
  docker run --rm --pull never --network none --user vscode --entrypoint /bin/bash "$feature_image" -ec '
    test ! -x /usr/local/cargo/bin/rustup
    test ! -x "$HOME/.cargo/bin/rustup"
    if command -v rustup; then exit 1; fi
  '
fi
node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash -ec '
  test "$(id -un)" = vscode
  test -w "$CARGO_HOME"
  test -w "$RUSTUP_HOME"
  go version
  python --version
  uv --version
  ruff --version
  dotnet --list-sdks
  git --version
  gh --version
  git lfs version
  sqlite3 --version
  prettier --version
'
echo SEMIO_DEVCONTAINER_FEATURE_TOOLS_PASS
dind_status=0
node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash -c '
  for attempt in {1..35}; do
    if docker version --format "{{.Server.Version}}" 2>/dev/null; then exit 0; fi
    sleep 1
  done
  docker version --format "{{.Server.Version}}"
  result=$?
  sudo -n tail -100 /tmp/dockerd.log || true
  exit "$result"
' || dind_status=$?
printf 'SEMIO_DEVCONTAINER_DIND_EXIT %s\n' "$dind_status"
lifecycle_environment=(--remote-env SEMIO_LANGUAGE=en --remote-env SEMIO_SOURCE_SNAPSHOT_MODE=digest)
run_terminal_hooks() {
  local failed=0 stage result mode=exact scope_label=EXACT_HOOK
  if [[ -f /cold-hook-bodies ]]; then mode=body; scope_label=HOOK_BODY; fi
  for stage in postStartCommand postAttachCommand; do
    result=0
    printf 'SEMIO_DEVCONTAINER_%s_BEGIN %s\n' "$scope_label" "$stage"
    node "$cli" exec "${scope[@]}" --container-id "$container" "${lifecycle_environment[@]}" node -e '
      const {spawn}=require("node:child_process"),config=require("./.devcontainer/devcontainer.json");
      let [program,...argv]=config[process.argv[1]];
      if(process.argv[2]==="body"){
        const assert=require("node:assert/strict"),project=require("./📋️project.json");
        const policy=require("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json").hostCapacity;
        const suffix=process.argv[1]==="postStartCommand"?"start":"attach";
        const id="setup-devcontainer-"+suffix;
        assert.deepEqual([program,...argv],["repo","run","workspace:"+id]);
        const target=project.targets[id],body=["./📜️script.ts","setup","devcontainer",suffix];
        assert.equal(target.executor,"repo:script");
        assert.equal(target.cache,false);
        assert.equal(target.dependsOn,undefined);
        assert.equal(target.options.command,["repo",...body].join(" "));
        assert.equal(target.metadata.semio.cache.class,"side-effecting");
        const memory=policy.kinds.script.megabytes;
        assert(Number.isSafeInteger(memory)&&memory>0);
        argv=["--lang=en","capacity","run","--memory="+memory,"--cpu=1","--","repo",...body];
      }
      const step=spawn(program,argv,{stdio:"inherit",detached:true});
      const signal=name=>{if(step.pid)try{process.kill(-step.pid,name)}catch(error){if(error.code!=="ESRCH")throw error}};
      let expired=false,force;
      const timer=setTimeout(()=>{
        expired=true;
        console.error("Declared hook exceeded the verification command budget");
        signal("SIGTERM");
        force=setTimeout(()=>signal("SIGKILL"),5000);
      },600000);
      step.on("error",error=>console.error(error.message));
      step.on("close",status=>{
        clearTimeout(timer);
        clearTimeout(force);
        process.exitCode=expired?124:(status??1);
      });
    ' "$stage" "$mode" || result=$?
    printf 'SEMIO_DEVCONTAINER_%s_EXIT %s %s\n' "$scope_label" "$stage" "$result"
    if [[ $result != 0 ]]; then failed=1; fi
  done
  return "$failed"
}

if [[ -f /cold-f3d-provider.tar ]]; then
  probe=$(docker exec --interactive --user vscode --workdir / "$container" /bin/bash -ec '
    stage=$(mktemp -d /tmp/semio-f3d-provider.XXXXXX)
    tar -xf - --no-same-owner -C "$stage"
    printf "%s\n" "$stage"
  ' </cold-f3d-provider.tar)
  [[ $probe =~ ^/tmp/semio-f3d-provider\.[A-Za-z0-9]+$ ]]
  node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash "$probe/probe.sh"
  [[ $dind_status == 0 ]]
  echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_F3D_PROVIDER_PASS
  exit 0
fi
if [[ -f /cold-rustup-provider ]]; then
  probe=$(docker exec --interactive --user vscode --workdir / "$container" /bin/bash -ec '
    path=$(mktemp /tmp/semio-rustup-provider.XXXXXX)
    cat > "$path"
    printf "%s\n" "$path"
  ' </cold-rustup-provider)
  [[ $probe =~ ^/tmp/semio-rustup-provider\.[A-Za-z0-9]+$ ]]
  node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash "$probe"
  [[ $dind_status == 0 ]]
  echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_RUSTUP_PROVIDER_PASS
  exit 0
fi
if [[ -f /cold-replay-hooks ]]; then
  node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash -ec '
    verified=$(node "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs")
    test "$verified" = "$(command -v repo)"
    "$verified" --version
  '
  run_terminal_hooks
  if [[ $dind_status != 0 ]]; then exit "$dind_status"; fi
  if [[ -f /cold-hook-bodies ]]; then
    echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_TERMINAL_HOOK_BODIES_PASS
  else
    echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_TERMINAL_HOOKS_PASS
  fi
  exit 0
fi
node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash -ec '
  test "$(findmnt --noheadings --output FSTYPE --target /tmp)" = tmpfs
  options=$(findmnt --noheadings --output OPTIONS --target /tmp)
  [[ ,$options, != *,noexec,* ]]
'
staged=$(tar -C / -cf - cold-native cold-docker | docker exec --interactive --user 0:0 --workdir / "$container" /bin/bash -ec '
  stage=$(mktemp -d /tmp/semio-probe.XXXXXX)
  chmod 755 "$stage"
  tar -x --no-same-owner -C "$stage"
  printf "%s\n" "$stage"
')
[[ $staged =~ ^/tmp/semio-probe\.[A-Za-z0-9]+$ ]]
node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash "$staged/cold-docker" activate "$staged/cold-native"
if [[ -f /cold-repair-rustup ]]; then
  node "$cli" exec "${scope[@]}" --container-id "$container" /bin/bash -ec '
    test "$(id -un)" = vscode
    test "$(uname -m)" = aarch64
    test "$RUSTUP_HOME" = /usr/local/rustup
    test "$CARGO_HOME" = /usr/local/cargo
    rustup="$CARGO_HOME/bin/rustup"
    test -f "$rustup" && test ! -L "$rustup"
    test "$("$rustup" --version 2>/dev/null | cut -d " " -f 2)" = 1.29.0
    toolchain=nightly-2026-07-20-aarch64-unknown-linux-gnu
    grep -Fxq "channel = \"nightly-2026-07-20\"" rust-toolchain.toml
    test ! -L "$RUSTUP_HOME"
    test -d "$RUSTUP_HOME/toolchains"
    test ! -L "$RUSTUP_HOME/toolchains"
    target="$RUSTUP_HOME/toolchains/$toolchain"
    test -d "$target"
    test ! -L "$target"
    if "$rustup" run "$toolchain" rustc --version; then exit 1; fi
    "$rustup" toolchain uninstall "$toolchain"
    test ! -e "$target"
    echo SEMIO_DEVCONTAINER_INTERRUPTED_RUSTUP_RETIRED
  '
fi
data_folder=$(docker exec --user vscode --workdir / "$container" mktemp -d /tmp/semio-lifecycle.XXXXXX)
[[ $data_folder =~ ^/tmp/semio-lifecycle\.[A-Za-z0-9]+$ ]]
mode=()
stages=(postCreateCommand postStartCommand postAttachCommand)
if [[ -f /cold-postcreate-only ]]; then
  mode+=(--stop-for-personalization)
  stages=(postCreateCommand)
fi
status=0
node "$cli" run-user-commands "${scope[@]}" --container-id "$container" --container-data-folder "$data_folder" \
  "${lifecycle_environment[@]}" "${mode[@]}" 2>&1 | tee "$isolation/lifecycle.log" || status=$?
printf 'SEMIO_DEVCONTAINER_DECLARED_LIFECYCLE_EXIT %s\n' "$status"
if [[ $status != 0 ]]; then exit "$status"; fi
for stage in "${stages[@]}"; do
  grep -Fq "Running the $stage from devcontainer.json" "$isolation/lifecycle.log"
  printf 'SEMIO_DEVCONTAINER_DECLARED_HOOK_EXIT %s 0\n' "$stage"
done
if [[ $dind_status != 0 ]]; then exit "$dind_status"; fi
if [[ -f /cold-postcreate-only ]]; then
  echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_POSTCREATE_PASS
else
  echo SEMIO_LINUX_PRISTINE_DEVCONTAINER_PASS
fi
