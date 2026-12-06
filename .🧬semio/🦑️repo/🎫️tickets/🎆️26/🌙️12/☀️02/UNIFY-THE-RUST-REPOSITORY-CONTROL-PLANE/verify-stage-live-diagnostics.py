"""🔭 Validate live nested progress and final Cargo lock bytes through the public Stage command."""
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
env = dict(os.environ, SEMIO_CARGO_TIMING="1", SEMIO_PROOF_STAGE_LIVE_DIAGNOSTICS="1", SEMIO_PROOF_STAGE_LOCK_LANGUAGE="en")
sys.exit(subprocess.call([sys.executable,ticket/"verify-public-native-stage-lock.py",*sys.argv[1:]],env=env))
