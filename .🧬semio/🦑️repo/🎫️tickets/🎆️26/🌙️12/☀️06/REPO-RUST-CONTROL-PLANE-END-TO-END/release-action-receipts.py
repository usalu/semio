"""🎟️ Run CLI and MCP action receipt qualification when the exact producer settles."""
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
import runpy
import sys

ticket = Path(__file__).parent
run, source = sys.argv[1:]
sys.dont_write_bytecode = True
loader = spec_from_file_location("release_wait", ticket / "held-public-qualification.py")
waiter = module_from_spec(loader)
loader.loader.exec_module(waiter)
log = Path(".cache/f/runs") / run / "output.log"
waiter.wait_for_run(log)
prefix = '{"kind":"semio-private-frozen-release",'
with log.open(encoding="utf-8", errors="replace") as stream:
    (result,) = [json.loads(line) for line in stream if line.startswith(prefix)]
digest = result["receipt"]["sha256"]
for name in ("action-receipt-public.py", "action-receipt-mcp.py"):
    path = ticket / name
    sys.argv = [str(path), "--producer", run, "--source", source, "--receipt", digest]
    runpy.run_path(str(path), run_name="__main__")
