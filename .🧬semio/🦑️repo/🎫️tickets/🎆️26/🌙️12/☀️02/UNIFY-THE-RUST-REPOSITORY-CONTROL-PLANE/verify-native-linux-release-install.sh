#!/bin/bash
set -euo pipefail

modules='🧰️framework/🛍️products/🦑️repo/🔨️modules'
owner="$modules/💻️client/🔌️mcp"
candidate="$PWD/.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo"
receipt="${candidate%/*}/release-source.json"
verify="$owner/📥️installation/✅️verification/🟨️.mjs"
read -r subject binary receipt_digest < <(node --input-type=module - "$receipt" <<'JS'
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
const bytes = readFileSync(process.argv[2]);
const release = JSON.parse(bytes);
for (const digest of [release.source, release.binary.sha256]) assert.match(digest, /^[a-f0-9]{64}$/u);
console.log(release.source, release.binary.sha256, createHash("sha256").update(bytes).digest("hex"));
JS
)
digest_is() { printf '%s  %s\n' "$1" "$2" | sha256sum --check --status; }
digest_is "$binary" "$candidate"
digest_is "$receipt_digest" "$receipt"

private=$(mktemp -d /tmp/semio-release.XXXXXX)
trap 'rm -rf -- "$private"' EXIT
export CARGO_HOME="$HOME/.cargo" RUSTUP_HOME="$HOME/.rustup"
export PATH="$CARGO_HOME/bin:/usr/local/bin:/usr/bin:/bin"
export HOME="$private/home" USERPROFILE="$private/home" XDG_DATA_HOME="$private/data" XDG_CACHE_HOME="$private/cache"
export SEMIO_RUNTIME_CACHE="$PWD/.cache/b/t/m" SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en
export SEMIO_SOURCE_SNAPSHOT_MODE=off
mkdir "$HOME"
"$candidate" --lang=en run repo-mcp:install:release --exclude-dependencies --parallel=1
installed=$(node "$verify" "$candidate")
test "$installed" = "$HOME/.local/bin/repo"
. "$HOME/.profile"
test "$(command -v repo)" = "$installed"
node --input-type=module - "$installed" "$receipt_digest" "$binary" "$subject" <<'JS'
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync, realpathSync} from "node:fs";
import {dirname, join} from "node:path";
const [installed, receiptDigest, binary, subject] = process.argv.slice(2);
const base = join(process.env.HOME, ".local/share/semio/repo");
const current = JSON.parse(readFileSync(join(base, "current.json")));
const generation = join(base, "g", current.generation);
const pair = JSON.parse(readFileSync(join(generation, "pair.json")));
const physical = join(generation, "repo");
const receipt = readFileSync(join(generation, "release-source.json"));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
assert.equal(pair.frontend, binary);
assert.equal(pair.backend, null);
assert.equal(sha(readFileSync(physical)), binary);
assert.equal(sha(receipt), receiptDigest);
assert.equal(JSON.parse(receipt).source, subject);
console.log(JSON.stringify({physical: realpathSync(physical), public: realpathSync(installed), source: subject, binary, receiptDigest}));
JS
repo --version
test "$(repo --lang=en tools exec --light python -- -c 'print("SEMIO_NATIVE_GNU_INSTALL")')" = SEMIO_NATIVE_GNU_INSTALL
digest_is "$binary" "$candidate"
digest_is "$receipt_digest" "$receipt"
echo SEMIO_LINUX_PRISTINE_RELEASE_INSTALL_PASS
