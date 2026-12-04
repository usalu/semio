import os
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
artifacts = ticket / "🗑️generated"
check = [sys.executable, str(ticket / "verify-native.py")]
subprocess.run(check + ["dashboard-fleet-preview-standalone", "build", "-p", "semio-framework-repo-dashboard", "--bin", "semio"], check=True)
standalone = artifacts / os.environ.get("SEMIO_TICKET_TARGET", "entry") / "debug" / ("semio.exe" if os.name == "nt" else "semio")
assert standalone.is_file(), standalone
child = dict(os.environ, SEMIO_TEST_CLI=str(standalone), SEMIO_TEST_ARTIFACT_DIR=str(artifacts))
subprocess.run(check + ["dashboard-fleet-preview-terminal", "test", "-p", "semio-framework-repo-dashboard-terminal", "--lib", "readiness_progress_names_its_scope"], env=child, check=True)
subprocess.run(check + ["dashboard-fleet-preview-pty", "test", "-p", "semio-dashboard-journeys", "--test", "journeys", "the_fleet_shows_live_detail_and_store_loss_in_both_languages", "--", "--nocapture"], env=child, check=True)
