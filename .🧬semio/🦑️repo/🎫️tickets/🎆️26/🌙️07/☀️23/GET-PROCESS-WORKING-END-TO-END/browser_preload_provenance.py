"""🔐 Identify the preload bytes supplied by the browser runners."""
import hashlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DEFAULT = b'() => { window.__ctx = []; for (const t of ["webglcontextlost","webglcontextrestored","webglcontextcreationerror"]) document.addEventListener(t, e => window.__ctx.push([t, Math.round(performance.now())]), true); }'


def digest(scenario):
    if scenario == "process-actions-wu.json":
        source = "wu-preload.js"
    elif scenario in ("process-load-trace.json", "process-role-cycle.json"):
        source = None
    else:
        source = "actions-preload.js"
    data = (ROOT / source).read_bytes().rstrip(b"\n") if source else DEFAULT
    return hashlib.sha256(data).hexdigest()


def reconnect_digest():
    return hashlib.sha256((ROOT / "reconnect-preload.js").read_bytes()).hexdigest()
