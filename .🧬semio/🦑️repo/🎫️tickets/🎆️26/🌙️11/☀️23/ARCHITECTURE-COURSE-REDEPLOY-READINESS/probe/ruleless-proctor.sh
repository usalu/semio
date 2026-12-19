#!/bin/bash
# usage: ruleless-proctor.sh <scratch folder> <closure list> <out binary> — builds a proctor whose lifecycle decides a record-answer WITHOUT the arrival-order rule (the last arrival wins, as before): a clone of the proctor's crate closure in a scratch workspace, with the three lines of the rule removed from the scratch copy of the lifecycle. The shared worktree is only read.
set -e
S="$1"; LIST="$2"; OUT="$3"
SRC=/Users/ueli/Documents/semio
rm -rf "$S"; mkdir -p "$S"
cd "$SRC"
cp -c Cargo.lock rust-toolchain.toml rustfmt.toml "$S"/
cp -cR 🧰️framework "$S"/
mkdir -p "$S/🎓️teaching" && cp -cR 🎓️teaching/🛂️proctor 🎓️teaching/Cargo.toml 🎓️teaching/Cargo.lock "$S/🎓️teaching/"
python3 - "$SRC/Cargo.toml" "$S" "$LIST" <<'P'
import re,sys
src,scratch,lst=sys.argv[1:]
text=open(src).read()
start=text.index('members = [')
end=text.index('\n]\n',start)+3
members='members = [\n'+''.join('    "%s",\n'%d for d in open(lst).read().split('\n') if d and not d.startswith('🎓️teaching'))+']\n'
open(scratch+'/Cargo.toml','w').write(text[:start]+members+text[end:])
P
python3 - "$S" <<'P'
import sys
p=sys.argv[1]+'/🧰️framework/🛍️products/📚️course/🔨️modules/🧾️lifecycle/🦀️.rs'
s=open(p).read()
a='''    if found.answered.get(task).is_some_and(|held| *held > at || (*held == at && found.answers.get(task) == Some(answer))) {
        return Ok(Vec::new());
    }
'''
assert s.count(a)==1
open(p,'w').write(s.replace(a,''))
P
cd "$S"
TC=~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
export PATH="$TC:$PATH" RUSTC="$TC/rustc" RUSTC_WRAPPER= CARGO_TARGET_DIR="$S/target"
"$TC/cargo" build --offline -j 2 -p teaching-proctor --bin proctor --manifest-path 🎓️teaching/🛂️proctor/📦️packages/🦀️rust/Cargo.toml
cp "$S/target/debug/proctor" "$OUT"
