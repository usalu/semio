#!/bin/sh
# 🔬️ Builds one gateway that prints what each guest input call is granted, within one build turn: patches the copy, builds, keeps the binary in 🗑️generated/probe, takes the patch back. Run: NATIVE_FIRST=1 sh native-cargo.sh --hold sh probe-slice.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; F=".cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🦀️.rs"
mkdir -p "$T/🗑️generated/slice-probe"; cp "$F" "$T/🗑️generated/slice-probe/poll.rs.saved"
python3 - "$F" <<'PY'
import sys
p=sys.argv[1]; s=open(p).read()
old='''                if self.unit.progress().is_some() { self.input_progress_pending = true; }
                match status {
                    GuestRelayUnitStatus::Output => {'''
new='''                if self.unit.progress().is_some() { self.input_progress_pending = true; }
                if std::env::var_os("SEMIO_SLICE_PROBE").is_some() { static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if call % 500 == 0 { eprintln!("SEMIO_SLICE call={call} status={status:?} budget={input_budget:?} execution={execution:?} deadline_in={:?}", input_budget.deadline_us); } }
                match status {
                    GuestRelayUnitStatus::Output => {'''
assert s.count(old)==1; open(p,'w').write(s.replace(old,new))
PY
sh "$T/live-gateway.sh" && cp .cache/native-mcp/gateway-built "$T/🗑️generated/slice-probe/gateway"
code=$?
cp "$T/🗑️generated/slice-probe/poll.rs.saved" "$F"
exit $code
