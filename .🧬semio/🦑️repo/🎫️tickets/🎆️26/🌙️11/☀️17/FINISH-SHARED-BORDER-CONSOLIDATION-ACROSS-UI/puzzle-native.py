from pathlib import Path
import os,subprocess,sys
root=Path.cwd()
ticket=Path(__file__).parent
out=ticket/'🗑️generated'/'puzzle'
out.mkdir(parents=True,exist_ok=True)
env=os.environ.copy()
env.update(CARGO_HOME=str(root/'.cache/b/r/m/cargo/home'),CARGO_TARGET_DIR=str((out/'target').resolve()),CARGO_BUILD_BUILD_DIR=str((out/'build').resolve()),RUSTC='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc',RUSTC_WRAPPER='',CARGO_INCREMENTAL='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_BUILD_JOBS='1')
kind=sys.argv[1] if len(sys.argv)>1 else "retained"
if len(sys.argv)>2 and sys.argv[2]=="warm":
 warm=root/'.cache/b/r/m/u/l/lowpoly-current'
 env.update(CARGO_TARGET_DIR=str((warm/'t').resolve()),CARGO_BUILD_BUILD_DIR=str((warm/'b').resolve()),RUSTFLAGS='-Z threads=1')
variant=kind.split("-")[0]
manifest="🧰️framework/Cargo.toml" if kind=="diag" else "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/"+({"5d":"🖐️5d","2d":"◻️2d"}.get(variant,"🧊️3d"))+"/Cargo.toml"
targets={
 "retained":["-p","semio-s-artifact-puzzle-3d-mutations","--features","testing","--test","retained-mutation","--","every_frozen_case_matches_the_cold_decision_and_inverse_with_exact_quotes"],
 "cascade":["-p","semio-s-artifact-puzzle-3d-mutations","--features","testing","--test","retained-mutation","--","cascade_target_count_and_partial_retirement_match_cold"],
 "empty":["-p","semio-s-artifact-puzzle-3d-mutations","--features","testing","--test","retained-mutation","--","empty_selection_target_list_and_partial_retirement_match_cold"],
 "3d":["-p","semio-s-artifact-puzzle-3d-editor","--test","editor-panel-options","--test","editor-surface","--","gesture_scope_"],
 "5d":["-p","semio-s-artifact-puzzle-5d-v1-unit-tests","--lib","--","gesture_scope_"],
 "2d":["-p","semio-s-artifact-puzzle-2d-unit-tests","--features","testkit","--test","gesture-scope"],
 "2d-full":["-p","semio-s-artifact-puzzle-2d-unit-tests","--lib"],
 "5d-full":["-p","semio-s-artifact-puzzle-5d-v1-unit-tests","--lib"],
 "3d-full":["-p","semio-s-artifact-puzzle-3d-editor","--test","editor-panel-options","--test","editor-surface"],
 "diag":["-p","semio-framework-replication-retained","--test","original-diagnostic","--","target_list_is_independent_of_count_only_message"]
}
cmd=['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo','test']+([] if variant=='2d' else ['--offline'])+['--jobs','1','--manifest-path',manifest]+targets[kind]

with (out/(kind+'.log')).open('w') as stream:
 result=subprocess.run(cmd,env=env,stdout=stream,stderr=subprocess.STDOUT)
print('cargo exit',result.returncode)
print((out/(kind+'.log')).read_text(errors='replace')[-6000:])
sys.exit(result.returncode)
