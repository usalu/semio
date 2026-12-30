#!/bin/sh
# 🧪️ norm-frozen-law-tests.sh: the tests of the two sweep patches that no norm run holds, against the frozen tree.
# 1. every shard test the inventory names is in the sweep macro;
# 2. shard union and kind order: the two pure functions and their tests, cut out of the frozen source into a crate of their own, because the frozen tree holds no complete root workspace;
# 3. only with the argument `compliance`: the unit tests of norm compliance (read audit) in the frozen norm workspace.
# The probe runs in the isolated store, which takes no build lane.
# LAW_PRINT=1 prints the cut source and stops.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
F=$HOME/norm-frozen
A="$F/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️history-edit-acceptance"
[ -f "$F/.frozen-at" ] || { echo "no frozen tree" >&2; exit 2; }
probe=$(mktemp -d "${TMPDIR:-/tmp}/norm-law.XXXXXX")
mkdir "$probe/src"
python3 -I - "$A" "$probe" <<'PY'
import glob, json, os, re, sys
root, probe = sys.argv[1:]
read = lambda path: open(path, encoding="utf-8").read().replace("\r\n", "\n")
macro = read(os.path.join(root, "🦀️.rs"))
names = [name.split("::")[-1] for name in json.loads(read(glob.glob(os.path.join(root, "📋️inventory", "🧫️fixtures", "*.json"))[0]))["directAssertions"]]
missing = [name for name in names if "shard" in name and f"fn {name}(" not in macro]
assert not missing and sum("shard" in name for name in names) == 4, f"inventory and macro disagree: {missing}"
limits = read(glob.glob(os.path.join(root, "🚧️*", "🦀️.rs"))[0])
def cut(pattern):
    found = re.search(pattern, limits, re.M | re.S)
    assert found, pattern
    return found.group(0)
parts = [cut(r"^pub const ACCEPTANCE_SHARDS[^\n]*\n")] + [cut(rf"^pub\(super\) fn {name}\b.*?^}}\n") for name in ("acceptance_shard_leaves", "acceptance_kind_order")]
parts += [cut(rf"^#\[cfg\(test\)\]\n#\[test\]\nfn {name}\w*\(\).*?^}}\n") for name in ("acceptance_shards_", "acceptance_kind_order_")]
open(os.path.join(probe, "src", "lib.rs"), "w", encoding="utf-8").write("\n".join(parts).replace("pub(super) ", "pub(crate) "))
open(os.path.join(probe, "Cargo.toml"), "w", encoding="utf-8").write('[package]\nname = "norm-law-probe"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n')
print(f"[law] inventory and macro agree on {len(names)} assertions")
PY
[ "${LAW_PRINT:-}" ] && { cat "$probe/src/lib.rs"; rm -r "$probe"; exit 0; }
cd "$here/../../../../../../.."
SEMIO_OFFLOAD=never repo capacity run --memory=1000 --cpu=1 -- repo cargo --store=isolated --configuration=prototype --parallelism=1 --language=en -- test --lib --offline --manifest-path "$probe/Cargo.toml"
rm -r "$probe"
[ "${1:-}" = compliance ] || exit 0
SEMIO_OFFLOAD="${NORM_OFFLOAD:-distribute}" exec repo capacity run --memory="${NORM_MEMORY:-1700}" --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism="${NORM_PARALLELISM:-12}" --language=en -- test --manifest-path "$F/✏️s/🔌️plugins/📕️norm/Cargo.toml" -p semio-s-plugin-norm-compliance --test unit --no-fail-fast --locked --features semio-framework-value/testkit
