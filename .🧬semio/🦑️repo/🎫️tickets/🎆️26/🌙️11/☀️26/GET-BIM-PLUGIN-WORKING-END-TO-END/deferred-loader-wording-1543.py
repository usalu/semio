"""🔤 Verifies the deferred file-import wording patch and emits the reviewed Markdown."""

import difflib
import hashlib
import runpy
from pathlib import Path

TICKET = Path(__file__).resolve().parent
API = runpy.run_path(str(TICKET / "overlay-preflight-1229.py"))
REVIEW = TICKET / "renderer-loader-drift-1449.md"
REVIEW_PIN = "14ee312eb3aad5a6d2e188ef52bd9a99dd00e01803cefe35dda351f4fd193a4b"
HELPER_PATH = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx"
HELPER_PIN = "6c2286007194e44e3cfdb3dcb48b2f5d9498ad1dd3c09233eea75da2350b653b"


def main():
    report = REVIEW.read_bytes()
    if hashlib.sha256(report).hexdigest() != REVIEW_PIN:
        raise ValueError("The exact two-call review changed")
    (path, _, known_live, _, _, two_calls, patch), = API["read_refresh_review"](report.decode("utf-8"), "z")
    live = Path(path).read_bytes()
    if API["digest"](live) != known_live:
        raise ValueError("The loader changed and needs a fresh review")
    prior = API["apply_diff"](live, patch)
    if API["digest"](prior) != two_calls:
        raise ValueError("The exact two-call result changed")
    generic = 'const reason = settledFaultNoticeV1(landed.fault, session.app, core.uiTerminologyRef.current).text;'
    guard = "            const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;\n"
    guard += "            if (refusal !== null) {\n"
    notice = "              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);\n"
    changed = API["replace_once"](prior.decode("utf-8"), guard + notice, guard + notice.replace('current);', 'current, "file");'))
    lines = changed.splitlines()
    if sum("settledFaultNoticeV1(" in line and ', "file")' in line for line in lines) != 3 or changed.count(generic) != 1:
        raise ValueError("The patched file-call scope is incorrect")
    proposed = changed.encode("utf-8")
    diff = "".join(difflib.unified_diff(live.decode("utf-8").splitlines(True), changed.splitlines(True),
                                       fromfile="current-live/" + path, tofile="proposed/" + path))
    if API["apply_diff"](live, diff) != proposed:
        raise ValueError("Independent patch application did not reproduce the proposed file")
    report = (f"# Deferred renderer file-refusal wording\n\n"
          f"Reviewed live loader SHA-256 `{known_live}`. Proposed local file SHA-256 `{API['digest'](proposed)}`. "
          f"The loader stage depends on the stable batch landing `{HELPER_PATH}` at SHA-256 `{HELPER_PIN}` "
          f"or a newly reviewed equivalent that supports the same optional file subject.\n\n"
          f"Retain the original direct transfer and outer file-refusal changes. The newer terminal refusal comes from the "
          f"file-import dispatch and only reports while the running signal is live and the same owner remains current. "
          f"The control-abort path cannot emit that notice after cancellation.\n\n"
          f"The shared dispatch helper also serves non-file pick controls and retains its generic call. "
          f"Before landing, recheck all current source witnesses and run the managed loader checks. "
          f"This is a local patch review and executes no renderer, build or Pages write.\n\n"
          f"```diff\n{diff}```")
    destination = TICKET / "deferred-loader-wording-1543.md"
    with destination.open("x", encoding="utf-8") as output:
        output.write(report + "\n")
    print(destination)


if __name__ == "__main__":
    main()
