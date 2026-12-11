"""🧪 Hand the acceptance attempt to the managed lifecycle runner."""
import os
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
os.execvp("repo", ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "launch-retained-sourcing-acceptance.ts"), *sys.argv[1:]])
