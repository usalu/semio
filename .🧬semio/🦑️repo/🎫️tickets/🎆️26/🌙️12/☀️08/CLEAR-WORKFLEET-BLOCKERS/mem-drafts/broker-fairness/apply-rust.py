import os,shutil,sys
ROOT=os.environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")
DIR=ROOT+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/"
DRY=len(sys.argv)>1 and sys.argv[1]=="--dry"
HERE=os.path.dirname(os.path.abspath(__file__))
path=DIR+"🦀️.rs"
s=open(path,encoding="utf-8").read()
def sub(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:70],s.count(old))
    s=s.replace(old,new)
sub('struct Watch { capacity: CapacityObserver, full: bool, tempfail: bool, foreign: bool }','struct Watch { capacity: CapacityObserver, full: bool, tempfail: bool, foreign: bool, started: u32 }\n\n/// 🔁️ What one run tells the retry loop: whether it ended only on units that waited too long, and how many units it started.\n#[derive(Default)]\nstruct Round { tempfail: std::sync::atomic::AtomicBool, started: std::sync::atomic::AtomicU32 }\n\n/// 🧱️ Whether a Cargo line announces the start of a unit.\nfn unit_start(text: &str) -> bool { let text = text.trim_start(); text.starts_with("Compiling ") || text.starts_with("Checking ") }\n\n/// ⏳️ The instant (milliseconds since the first run) the retry budget counts from: a round that started more units than the round before, and more than the one refused unit, made progress and starts the budget anew; any other round keeps the start of the first run.\n/// @see ./../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🥇️keep-place/🔣️.json\nfn retry_budget_start(began: u64, now: u64, started_before: u32, started: u32) -> u64 { if started > started_before && started > 1 { now } else { began } }')
sub('            match failure_line(text) {','            if unit_start(text) { seen.started += 1; }\n            match failure_line(text) {')
sub('invocation: &(dyn Fn() -> Option<i32> + Sync), remaining: bool, tempfail: &std::sync::atomic::AtomicBool) -> Run {','invocation: &(dyn Fn() -> Option<i32> + Sync), remaining: bool, round: &Round) -> Run {')
sub('            tempfail.store(code != 0 && seen.tempfail && !seen.foreign, std::sync::atomic::Ordering::Relaxed);','            round.tempfail.store(code != 0 && seen.tempfail && !seen.foreign, std::sync::atomic::Ordering::Relaxed);\n            round.started.store(seen.started, std::sync::atomic::Ordering::Relaxed);')
sub('    let (tempfail, began, mut round) = (std::sync::atomic::AtomicBool::new(false), std::time::Instant::now(), 0u32);','    let (round_state, origin, mut began, mut started_before, mut round) = (Round::default(), std::time::Instant::now(), 0u64, 0u32, 0u32);')
sub('        tempfail.store(false, std::sync::atomic::Ordering::Relaxed);\n','        round_state.tempfail.store(false, std::sync::atomic::Ordering::Relaxed);\n')
sub('|remaining| attempt(context, &store, invocation, remaining, &tempfail)).code;','|remaining| attempt(context, &store, invocation, remaining, &round_state)).code;')
sub('        if code == 0 || (context.stop)() || !tempfail.load(std::sync::atomic::Ordering::Relaxed) { return code; }\n        round += 1;','        if code == 0 || (context.stop)() || !round_state.tempfail.load(std::sync::atomic::Ordering::Relaxed) { return code; }\n        let (now, started) = (origin.elapsed().as_millis() as u64, round_state.started.load(std::sync::atomic::Ordering::Relaxed));\n        began = retry_budget_start(began, now, started_before, started);\n        started_before = started;\n        round += 1;')
sub('if !tempfail_again(began.elapsed(), pause) { return code; }','if !tempfail_again(std::time::Duration::from_millis(now - began), pause) { return code; }')
sub('#[cfg(test)]\n#[test]\nfn the_source_root_is_the_overlay_only_for_manifests_inside_it()','#[cfg(test)]\n#[test]\nfn the_retry_budget_counts_from_the_last_progress_like_the_shared_vectors() {\n    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/retry-budget.json")).unwrap();\n    for row in rows["budget"].as_array().unwrap() {\n        let number = |key: &str| row[key].as_u64().unwrap();\n        assert_eq!(retry_budget_start(number("beganMs"), number("nowMs"), number("startedBefore") as u32, number("started") as u32), number("expectedBeganMs"), "{}", row["name"]);\n    }\n    assert!(unit_start("   Compiling a v0.1.0") && unit_start("Checking b v0.1.0") && !unit_start("warning: unused"));\n}\n\n#[cfg(test)]\n#[test]\nfn the_source_root_is_the_overlay_only_for_manifests_inside_it()')
if DRY:
    out="/private/tmp/claude-501/s/321433564497/scratchpad/hooks-patched.rs";open(out,"w",encoding="utf-8").write(s);print("dry run ok",out);sys.exit(0)
tests=os.path.normpath(DIR+"../🧪️tests")
os.makedirs(tests,exist_ok=True)
shutil.copy(HERE+"/vectors.json",tests+"/retry-budget.json")
open(path,"w",encoding="utf-8").write(s)
print("applied")
