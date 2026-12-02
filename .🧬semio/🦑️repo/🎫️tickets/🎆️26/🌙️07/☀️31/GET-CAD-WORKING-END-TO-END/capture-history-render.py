"""🔎 Read the saved and reloaded render witness at the existing native test's diff point."""

import os
import subprocess
from pathlib import Path


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]
EDITOR = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
log = GENERATED / "link-cad-history-retirement-current.log"
entry = next(line for line in log.read_text(errors="replace").splitlines() if line.lstrip().startswith("Running ") and "cad_editor_history_convergence" in line)
binary = Path(entry.rsplit(" (", 1)[1][:-1])
paths = [GENERATED / f"history-reload-render-{kind}.json" for kind in ("saved", "reloaded")]
code = (
    "import pathlib; error=lldb.SBError(); frame=lldb.frame; process=frame.thread.process; "
    "regs=[frame.FindRegister('x'+str(i)).GetValueAsUnsigned() for i in range(4)]; "
    f"paths={list(map(str, paths))!r}; "
    "print('argument lengths', regs[1], regs[3]); "
    "[pathlib.Path(path).write_bytes(process.ReadMemory(addr, length, error)) "
    "for path, addr, length in zip(paths, regs[::2], regs[1::2]) if 0 < length < 16 * 1024 * 1024]"
)
with (GENERATED / "history-reload-diff-debugger.log").open("w") as output:
    result = subprocess.run([
        "lldb", "--batch", "-o", "breakpoint set --func-regex acceptance_text_difference", "-o", "run", "-o", "script " + code,
        "--", str(binary), "--exact", "context::child_history_edits_end_to_end", "--test-threads=1", "--nocapture",
    ], cwd=EDITOR, env={**os.environ, "RUST_MIN_STACK": "67108864"}, stdout=output, stderr=subprocess.STDOUT, timeout=220)
    print(f"Debugger exit {result.returncode}", file=output)
raise SystemExit(0 if all(p.is_file() and p.stat().st_size for p in paths) else 1)
