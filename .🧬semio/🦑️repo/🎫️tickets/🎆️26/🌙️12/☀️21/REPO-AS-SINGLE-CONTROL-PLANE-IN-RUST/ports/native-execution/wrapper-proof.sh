#!/bin/sh
# 🫱️ Starts the real native owner wrapper of a checkout through the engine, with no network and no write outside the scratch folder.
# usage: wrapper-proof.sh <repo-cli test binary> <built repo binary> <new scratch folder> <runtime cache>
set -eu
[ $# -eq 4 ] || { echo "usage: $0 <test binary> <repo binary> <new folder> <runtime cache>" >&2; exit 2; }
binary=$1 repo=$2 folder=$3 runtimes=$4
[ ! -e "$folder" ] || { echo "exists already: $folder" >&2; exit 2; }
mkdir -p "$folder/home" "$folder/tmp" "$folder/bin" "$folder/fleet/mesh"
folder=$(cd "$folder" && pwd -P)
cp "$repo" "$folder/bin/repo"
only="(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath \"$folder\") (subpath \"/dev\"))"
said=$(env -i HOME="$folder/home" TMPDIR="$folder/tmp" PATH="$folder/bin:/usr/bin:/bin" SEMIO_FLEET_MESH_DIR="$folder/fleet/mesh" SEMIO_RUNTIME_CACHE="$runtimes" \
    SEMIO_REPO_SELF_REINSTALL=off RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local SEMIO_PROOF_REPO="$folder/bin/repo" \
    /usr/bin/sandbox-exec -p "$only" "$binary" a_proof_starts_the_real_wrapper --ignored --test-threads=1 --nocapture 2>&1) && status=0 || status=$?
printf '%s\n' "$said"
if [ "$status" -eq 0 ] && printf '%s' "$said" | grep -q "1 passed"; then echo "PROOF ok: the wrapper"; else echo "PROOF FAILED: the wrapper (exit $status)"; exit 1; fi
