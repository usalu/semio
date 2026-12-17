"""📥 Wait for the quoted release producer and qualify its scoped public input route."""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import sys

sys.dont_write_bytecode = True
siblings = Path(__file__).parent
spec = spec_from_file_location("held_public_qualification", siblings / "held-public-qualification.py")
qualification = module_from_spec(spec)
spec.loader.exec_module(qualification)
log = Path(sys.argv[1]).resolve(strict=True)
print(f"Waiting for the retained frontend from {log.parent.name}", flush=True)
qualification.wait_for_run(log)
candidate, digest = qualification.qualification(log, frozen=True)
print(f"Held frontend SHA-256 {digest}", flush=True)
status, diagnostic, output = qualification.run(candidate, "scoped-inputs-public-smoke.py")
print(output, end="")
print(diagnostic, end="", file=sys.stderr)
raise SystemExit(status)
