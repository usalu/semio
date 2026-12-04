#!/usr/bin/env bash
set -euo pipefail

machine=/home/ueli/.local/share/semio/wsl-validation
mountpoint=/mnt/semio-check
lane="$machine"
if [[ "${1:-}" = graph-publication-tests ]]; then lane="$machine/graph-publication"; fi
if [[ "${1:-}" = graph-publication-focused ]]; then lane="$machine/graph-publication-focused"; fi
if [[ "${1:-}" = fem-node ]]; then lane="$machine/fem-node"; fi
if [[ "${1:-}" = snapshot-lease-tests || "${1:-}" = checkout-snapshot-tests ]]; then lane="$machine/snapshot-lease-check"; fi
install -d -o ueli -g ueli "$machine" "$lane" "$lane/lower" "$lane/upper" "$lane/work" "$machine/cache" "$machine/bin"
install -d "$mountpoint"
if [[ "${1:-}" = graph-publication-focused ]]; then
    mount --bind /mnt/c/semio "$mountpoint"
    mount -o remount,bind,ro "$mountpoint"
    findmnt -no OPTIONS "$mountpoint" | grep -qw ro
else
    mount --bind /mnt/c/semio "$lane/lower"
    mount -o remount,bind,ro "$lane/lower"
    mount -t overlay overlay -o "lowerdir=$lane/lower,upperdir=$lane/upper,workdir=$lane/work" "$mountpoint"
    test "$(findmnt -no FSTYPE "$mountpoint")" = overlay
fi
test -d "$mountpoint/.cache" && test ! -L "$mountpoint/.cache"
if [[ "${1:-}" = fem-node || "${1:-}" = graph-publication-tests || "${1:-}" = graph-publication-focused ]]; then
    storage=/mnt/semio-cache-check
    image=/mnt/g/semio-offload/fem-linux-test-cache.ext4
    test -f "$image" && test ! -L "$image"
    test "$(blkid -p -s LABEL -o value "$image")" = semio-fem-test
    mapfile -t attached < <(losetup -j "$image" -O NAME --noheadings)
    if (( ${#attached[@]} == 1 )); then
        mount -t ext4 "${attached[0]}" "$storage"
    else
        test "${#attached[@]}" -eq 0
        mount -o loop "$image" "$storage"
    fi
    test -d "$storage/cache" && test -d "$storage/cargo"
    mount --bind "$storage/cache" "$mountpoint/.cache"
else
    mount --bind "$machine/cache" "$mountpoint/.cache"
fi
test "$(stat -f -c %T "$mountpoint/.cache")" = ext2/ext3

endpoint="$mountpoint/node_modules"
if [[ "${1:-}" != graph-publication-focused ]]; then
    if test -L "$endpoint"; then
        case "$(readlink "$endpoint")" in
          /mnt/c/semio/.cache/b/d/m/j/*/node_modules) unlink "$endpoint" ;;
          *) printf '%s\n' 'Unexpected workspace package binding' >&2; exit 1 ;;
        esac
    elif test -e "$endpoint"; then
        test -d "$lane/upper/node_modules"
    fi
fi
cd "$mountpoint"
native_path=/home/ueli/.local/bin:/home/ueli/.cargo/bin:/usr/local/bin:/usr/bin:/bin
runuser -u ueli -- env "PATH=$native_path" sh -c "command -v cc"
if [[ "${1:-}" = fem-node ]]; then
    runuser -u ueli -- env "PATH=$native_path" node --input-type=module -e 'const {prepareBootstrapWorkspaceV1} = await import(new URL(process.argv[1], "file://" + process.cwd() + "/")); prepareBootstrapWorkspaceV1(process.cwd(), () => {});' "./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🔗️workspace.mjs"
    manifest=✏️s/🔌️plugins/🏗️fem/⚙️engine/📍node/Cargo.toml
    runuser -u ueli -- env "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint" "CARGO_HOME=$storage/cargo" "$machine/bin/repo" --lang=en cargo --store=isolated --configuration=prototype --parallelism=2 -- test --manifest-path "$manifest" --locked -p semio-s-fem-node
    exit
fi
if [[ "${1:-}" = snapshot-lease-tests || "${1:-}" = checkout-snapshot-tests ]]; then
    identity='🧰️framework/🔨️modules/🏃️process/🔖️identity'
    mount --bind "/mnt/c/semio/$identity" "$mountpoint/$identity"
    mount -o remount,bind,ro "$mountpoint/$identity"
    test_file="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🧪️tests/🟦️.ts"
    if [[ "${1:-}" = checkout-snapshot-tests ]]; then
        checkout='🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot'
        mount --bind "/mnt/c/semio/$checkout" "$mountpoint/$checkout"
        mount -o remount,bind,ro "$mountpoint/$checkout"
        test_file="./$checkout/🧪️tests/🟦️.ts"
        installed_modules="$(realpath /mnt/c/semio/node_modules)"
        case "$installed_modules" in
            /mnt/c/semio/.cache/b/d/m/j/*/node_modules) ;;
            *) printf '%s\n' 'Cannot locate the repository-installed Ajv oracle' >&2; exit 1 ;;
        esac
        for name in ajv fast-deep-equal fast-uri json-schema-traverse require-from-string; do
            test -f "$installed_modules/$name/package.json"
            target="$mountpoint/node_modules/$name"
            install -d "$target"
            mount --bind "$installed_modules/$name" "$target"
            mount -o remount,bind,ro "$target"
        done
    fi
    runuser -u ueli -- env "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint" "$machine/bin/repo" --lang=en tools exec --light bun -- test "$test_file" --timeout 30000
    exit
fi
if [[ "${1:-}" = graph-publication-tests || "${1:-}" = graph-publication-focused ]]; then
    test_file="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🧪️tests/🟦️.ts"
    scratch="$storage/graph-publication-scratch"
    install -d -o ueli -g ueli "$scratch"
    run_repo=(runuser -u ueli -- env "BUN_RUNTIME_TRANSPILER_CACHE_PATH=${BUN_RUNTIME_TRANSPILER_CACHE_PATH:-0}" "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint" "SEMIO_SOURCE_SNAPSHOT_MODE=off" "TMPDIR=$scratch" "TMP=$scratch" "TEMP=$scratch" "$machine/bin/repo")
    if [[ "${1:-}" = graph-publication-focused ]]; then
        linux_modules="$storage/cache/b/d/m/j/4cf6b0dd2ad013747e0d/node_modules"
        for package in ajv esbuild @esbuild/linux-x64 vite @semio-tech/process; do
            test -f "$linux_modules/$package/package.json"
        done
        test -x "$linux_modules/@esbuild/linux-x64/bin/esbuild"
        resolved_endpoint="$(realpath "$endpoint")"
        case "$resolved_endpoint" in
            /mnt/c/semio/.cache/b/d/m/j/*/node_modules) ;;
            *) printf '%s\n' 'Unexpected shared dependency endpoint' >&2; exit 1 ;;
        esac
        mount --bind "$linux_modules" "$resolved_endpoint"
        mount -o remount,bind,ro "$resolved_endpoint"
        if [[ ${2:-} = time-travel-birth ]]; then
            test_file='./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/🟦️.ts'
            source='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts'
            sha256sum $source $test_file
            ${run_repo[@]} --lang=en tools exec --light bun -- test $test_file --test-name-pattern 'the time travel command receives'
            sha256sum $source $test_file
            exit
        fi
        if [[ "${2:-}" = fem-proof-controller ]]; then
            proof_dir="${BASH_SOURCE[0]%/*}"
            proof_source="$mountpoint/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs"
            sha_before="$(sha256sum "$proof_source" | cut -d' ' -f1)"
            proof_rustc="/home/ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin/rustc"
            test -x "$proof_rustc"
            "${run_repo[@]}" --lang=en tools exec --light bun -- "$proof_dir/fem-proof-controller-law.mjs" "$proof_rustc"
            test "$(sha256sum "$proof_source" | cut -d' ' -f1)" = "$sha_before"
            exit
        fi
        source_names=("${test_file#./}" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🧪️tests/📦️transaction/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts")
        test_file="./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/🟦️.ts"
        source_names=("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/🔌️duplex/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/🔌️duplex/🔣️.json" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json")
        if [[ "${2:-}" = test-file-routing ]]; then
            test_file="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts"
            source_names=("${test_file#./}" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures/🔣️.json" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts")
        fi
        if [[ "${2:-}" = worker-error || "${2:-}" = worker-error-focused ]]; then
            test_file="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏷️worker-error/🟦️.ts"
            source_names=("${test_file#./}" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏷️worker-error/🔣️.json" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs")
        fi
        if [[ "${2:-}" = capacity-ledger ]]; then
            test_file="./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔐️ledger-update.test.ts"
            source_names=("${test_file#./}" "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📊️ledger-update.json" "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts")
        fi
        witnesses=()
        source_digests=()
        trap 'if (( ${#witnesses[@]} )); then rm -f -- "${witnesses[@]}"; fi' EXIT
        for relative in "${source_names[@]}"; do
            source="$mountpoint/$relative"
            witness="$(mktemp "$scratch/graph-test-source.XXXXXX")"
            witnesses+=("$witness")
            sha_before="$(sha256sum "$source" | cut -d' ' -f1)"
            cp -- "$source" "$witness"
            test "$(sha256sum "$witness" | cut -d' ' -f1)" = "$sha_before"
            test "$(sha256sum "$source" | cut -d' ' -f1)" = "$sha_before"
            source_digests+=("$sha_before")
            chmod 0444 "$witness"
            mount --bind "$witness" "$source"
            mount -o remount,bind,ro "$source"
        done
        test_arguments=(test "$test_file")
        case "${2:-}" in
            test-file-routing) test_arguments+=(--test-name-pattern 'explicitly declared coordinator|corpus routes') ;;
            rollback-source) test_arguments+=(--test-name-pattern 'rollback Source') ;;
            selected-custody) test_arguments+=(--test-name-pattern 'rolls back when selected source custody fails before commit') ;;
        esac
        if [[ "${2:-}" = owned || "${2:-}" = worker-error ]]; then
            SEMIO_SOURCE_SNAPSHOT_MODE=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "${run_repo[@]}" test-file --lang=en "$test_file"
        else
        BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "${run_repo[@]}" --lang=en tools exec --light bun -- "${test_arguments[@]}"
        fi
        for index in "${!source_names[@]}"; do
            test "$(sha256sum "/mnt/c/semio/${source_names[$index]}" | cut -d' ' -f1)" = "${source_digests[$index]}"
        done
        exit
    fi
    "${run_repo[@]}" --lang=en dependencies sync --scope .
    "${run_repo[@]}" test-file --lang=en "$test_file"
    exit
fi
if [[ "${1:-}" = scheduler-tests ]]; then
    test_file="./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🟦️.ts"
    runuser -u ueli -- env "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint" "$machine/bin/repo" --lang=en tools exec --light bun -- test "$test_file"
    exit
fi
if [[ "${1:-}" = preflight ]]; then
    runuser -u ueli -- env "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint" "$machine/bin/repo" --lang=en preflight
    exit
fi
runuser -u ueli -- env "PATH=$native_path" node "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🟨️.mjs" "$machine/bin"
file "$machine/bin/repo"
runuser -u ueli -- env "PATH=$native_path" "$machine/bin/repo" --semio-seed-probe
