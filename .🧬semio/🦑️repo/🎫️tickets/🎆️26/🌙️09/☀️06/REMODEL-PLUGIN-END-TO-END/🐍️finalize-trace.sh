#!/bin/sh
# 🩺️ Runs scripted Finalize cases on a frozen copy whose job ledger prints the call path of a refused receipt, then restores the ledger. Usage (repo root): sh <this file> <ops,leaves,bytes> ...
ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
ledger="$HOME/.rb/rm/🧰️framework/🔨️modules/🧵️job/⏱️context/📒️ledger/🦀️.rs"
cp "$ledger" "$ticket/🗑️generated/ledger.keep" || exit 3
trap 'cp "$ticket/🗑️generated/ledger.keep" "$ledger"; rm -f "$ticket/🗑️generated/ledger.keep"' EXIT
python3 -I - "$ledger" <<'P'
import sys
p=sys.argv[1];t=open(p).read();a='if !admitted{return Err(ValueError::invariant("job child receipt exceeds'
assert t.count(a)==1
open(p,"w").write(t.replace(a,'if !admitted&&semio_framework_trace::runtime_diagnostics_enabled(){eprintln!("REFUSED RECEIPT {progress:?} posted {:?} retained {:?}\\n{}",self.retained_progress,self.retained,std::backtrace::Backtrace::force_capture());}'+a))
P
sh "$ticket/🐍️scripted-finalize.sh" 1,1,64
cd "$HOME/.rb/rm/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling" || exit 3
for case in "$@"; do
  echo "== $case"
  SEMIO_RUNTIME_DIAGNOSTICS=1 SEMIO_SCRIPTED_RUN="$case" RUST_MIN_STACK=33554432 CARGO_MANIFEST_DIR="$PWD" "$ticket/🗑️generated/scripted/editor" scripted_run_finalizes --nocapture 2>&1 | grep -aE "blocked in a run|REFUSED|^ *[0-9]+: |job child|made no|panicked|finalized in|test result" | grep -av "backtrace\|core::ops\|std::\|test::" | cut -c1-900 | head -60
done
