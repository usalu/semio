#!/bin/bash
# 🧪️ Tests make-clone.sh against a throwaway live tree: a clean clone passes, a .cache link and a cargo build-dir outside the clone are refused, --run pins both cargo folders inside the clone, workspace links point at the clone's own copy even in read-only folders, and a linked top-level entry is copied as its target.
set -u
H=$(cd "$(dirname "$0")/.." && pwd)/make-clone.sh; W=$(cd "$(mktemp -d)" && pwd -P); fail=0
check(){ if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (expected $3, got $2)"; fail=1; fi; }
L=$W/live; mkdir -p "$L/src" "$L/.cache/b" "$L/.cargo"; echo x > "$L/src/a.txt"
printf 'target-dir = ".cache/b/t"\nbuild-dir = ".cache/b/b"\n' > "$L/.cargo/config.toml"
export MAKE_CLONE_SRC=$L
bash "$H" "$W/c1" src .cargo >/dev/null; check "clean clone is made" "$?" 0
mkdir -p "$W/c1/.cache"
bash "$H" --run "$W/c1" bash -c 'echo "$CARGO_TARGET_DIR|$CARGO_BUILD_BUILD_DIR"' > "$W/out"; check "--run succeeds" "$?" 0
case "$(tail -1 "$W/out")" in "$(cd "$W/c1" && pwd -P)/.cache/b/t|$(cd "$W/c1" && pwd -P)/.cache/b/b") r=0;; *) r=1;; esac; check "--run pins both cargo folders inside the clone" "$r" 0
rm -rf "$W/c1/.cache"; ln -s "$L/.cache" "$W/c1/.cache"
bash "$H" --verify "$W/c1" >/dev/null; check "a .cache link into the live tree is refused" "$?" 1
bash "$H" --run "$W/c1" true >/dev/null; check "--run refuses an unsealed clone" "$?" 3
rm "$W/c1/.cache"; mkdir "$W/c1/.cache"; printf 'build-dir = "../live/.cache/b"\n' > "$W/c1/.cargo/config.toml"
bash "$H" --verify "$W/c1" >/dev/null; check "a cargo build-dir outside the clone is refused" "$?" 1
ln -s "$L/src/a.txt" "$L/src/link.txt"; mkdir -p "$L/other"; echo y > "$L/other/b.txt"; ln -s "$L/other/b.txt" "$L/src/far.txt"
bash "$H" "$W/c2" src .cargo >/dev/null
check "a link to a live file the clone has points at the clone's copy" "$(readlink "$W/c2/src/link.txt")" "$W/c2/src/a.txt"
check "a link to a live file the clone lacks becomes a real copy" "$( [ -f "$W/c2/src/far.txt" ] && [ ! -L "$W/c2/src/far.txt" ] && echo 0 || echo 1)" 0
mkdir -p "$L/pkgs/p1" "$L/nm"; echo live > "$L/pkgs/p1/i.ts"; ln -s "$L/pkgs/p1" "$L/nm/p1"; ln -s "$L/nm" "$L/top-link"; chmod a-w "$L/nm"
bash "$H" "$W/c3" pkgs nm top-link >/dev/null; check "a clone with read-only link folders is made" "$?" 0
check "a workspace link points at the clone's own copy" "$(readlink "$W/c3/nm/p1")" "$W/c3/pkgs/p1"
check "a linked top-level entry is copied as its target" "$( [ -d "$W/c3/top-link" ] && [ ! -L "$W/c3/top-link" ] && echo 0 || echo 1)" 0
chmod -R u+w "$L/nm" "$W/c3" 2>/dev/null
rm -rf "$W"; exit $fail
