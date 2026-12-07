"""🛑️ Run the current full headless terminal laws with verified native dependencies."""
from pathlib import Path
import runpy
import subprocess
import sys

ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket / "verify-graph-paid-label.py"))
dashboard = Path(sys.argv[1]).resolve()
out = ticket / "🗑️generated" / "dash-proof"
scratch = out / "scratch"
scratch.mkdir(parents=True, exist_ok=True)
root = proof["root"]
compile_package = proof["compile_package"]
for owner, crate, features in [
    (root / "🧰️framework/🔨️modules/🏃️process/🧭️routing/🏠️workspace", "semio_framework_process_routing_workspace", ()),
    (root / "🧰️framework/🔨️modules/🧪️test/🧲️fixture-reader", "semio_framework_test_fixtures", ()),
    (dashboard / "📂️workspace/🖥️view", "semio_framework_repo_dashboard_source_view", ("testkit",)),
    (dashboard / "🖥️terminal", "semio_framework_repo_dashboard_terminal", ("testkit",)),
]:
    artifact = out / f"lib{crate}.rlib"
    if "--reuse-rebuilt-libraries" in sys.argv:
        assert artifact.is_file(), artifact
        proof["built"][crate] = artifact
    else:
        compile_package(owner, artifact, features=features)
laws = dashboard / "🖥️terminal/🧪️tests/🏛️laws"
actor = out / "laws"
compile_package(laws, actor, test=True)
env = {**proof["env"], "CARGO_MANIFEST_DIR": str(laws / "📦️packages/🦀️rust"), "SEMIO_WORKSPACE_ROOT": str(root),
       "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch)}
subprocess.run([actor, "--test-threads=1", "the_launched_task_advertises_stop_through_pending_and_running"], env=env, check=True)
subprocess.run([actor, "--test-threads=1"], env=env, check=True)
