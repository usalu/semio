"""🔒️ Re-enter a qualification driver under the repository's exact Source lease."""
import os
from pathlib import Path
import sys


def hold_qualification_source(workspace, digest):
    """🧷️ Keep the managed generation held until this driver and its children finish."""
    if os.environ.get("SEMIO_QUALIFICATION_SOURCE_HELD") == digest:
        return
    holder = Path(__file__).with_name("with-qualification-source.ts")
    os.execvp("repo", ["repo", "tools", "exec", "--light", "node", "--", "--experimental-strip-types",
                      str(holder), str(workspace), digest, "--", "tools", "exec", "--light", "python",
                      "--", str(Path(sys.argv[0]).resolve()), *sys.argv[1:]])
