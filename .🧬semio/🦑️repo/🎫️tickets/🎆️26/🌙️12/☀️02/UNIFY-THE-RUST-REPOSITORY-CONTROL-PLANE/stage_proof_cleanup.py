"""🧹 Retire disposable Stage overlays after their terminal proof and independent oracle."""

from contextlib import contextmanager
import json
import os
from pathlib import Path
import subprocess
import sys


@contextmanager
def stage_proofs(root):
    rows = []

    def retire():
        if not rows:
            return
        ticket = Path(__file__).resolve().parent
        env = dict(os.environ, SEMIO_LAND_CACHE=str(root/".cache/l"))
        subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--",
                        ticket/"retire-closed-stage-proof-overlays.ts","-"], cwd=root, env=env,
                       input=json.dumps(rows),text=True,stdout=sys.stderr,timeout=300,check=True)

    try:
        yield rows
    except BaseException as error:
        try:
            retire()
        except (OSError,subprocess.SubprocessError) as cleanup:
            error.add_note(f"Stage overlay retirement remains pending: {cleanup}")
        raise
    else:
        retire()
