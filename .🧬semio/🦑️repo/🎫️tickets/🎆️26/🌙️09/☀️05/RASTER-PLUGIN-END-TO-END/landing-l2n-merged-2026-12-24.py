#!/usr/bin/env python3
"""🛬️ The landing tool pointed at version 2's tree l2n. Same verbs and batches as `landing-l2-merged-2026-12-24.py`; the
patches already inside l2n are no longer applied on top. Do not plan until version 2 has passed the browser test."""
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
TOOL = HERE / "landing-l2-merged-2026-12-24.py"
tool = {"__name__": "landing", "__file__": str(TOOL)}
exec(compile(TOOL.read_text(encoding="utf-8").split('if __name__ == "__main__":\n    verb')[0], str(TOOL), "exec"), tool)
tool.update(
    L2="/private/tmp/l2n",
    MANIFEST=HERE / "landing-l2n-2026-12-24.manifest.json",
    PLAN=HERE / "landing-l2n-merged-2026-12-24.manifest.json",
    CHECKED=HERE / "landing-l2n-checked-sources.json",
    AFTER=["guest-recovery-after-landing"],
)
# 🏔️ l2n holds half of another team's terrain change and removes its calls to build: none of the infinite world lands.
tool.update(KEEP_LIVE=tool["KEEP_LIVE"] + ("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/",))# 🔀️ content's hand merge of the transfer scope (l2n's supersede dialog onto live's retry): ported onto live, not merged.
SCOPE = tool["FRAME"] + "🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
tool.update(KEEP_LIVE=tool["KEEP_LIVE"] + (SCOPE,), PORTS=tool["PORTS"] + ["supersede-merge-transfer-scope-on-live"])

if __name__ == "__main__":
    main = 'if True:\n    verb' + TOOL.read_text(encoding="utf-8").split('if __name__ == "__main__":\n    verb')[1]
    exec(compile(main, str(TOOL), "exec"), tool)
