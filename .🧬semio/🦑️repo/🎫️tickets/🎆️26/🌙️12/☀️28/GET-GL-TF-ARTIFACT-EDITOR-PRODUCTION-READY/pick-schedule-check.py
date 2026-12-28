"""🧪 Run focused pick scheduling tests against the source definitions without the renderer link step."""

import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parents[7]
ENGINE = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
OPENING = ENGINE / "🎯️targets/🧊️wgpu/📂️shell-doc-open"
KERNEL = ROOT / "🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs"
TESTS = OPENING / "🧪️tests/🦀️.rs"
CASES = (
    "terminal_receipts_admit_only_the_matching_current_pick",
    "failed_files_wait_for_scoped_abort_and_missing_receipts_quarantine_the_owner",
    "failed_cleanup_quarantines_even_a_pick_waiting_to_begin",
    "retired_owners_release_their_pending_receipts",
)


def main():
    """🎫 Compile the scheduler and its kernel lifecycle with their focused tests."""
    lifecycle = re.search(
        r"#\[derive\(Default, Debug\)\]\npub struct PickLifecycle.*?\n}\n",
        KERNEL.read_text(encoding="utf-8"),
        re.S,
    ).group()
    scheduler = re.search(
        r"#\[derive\(Default\)\]\npub struct PickSchedule.*?(?=\n#\[cfg\(test\)\])",
        (OPENING / "🦀️.rs").read_text(encoding="utf-8"),
        re.S,
    ).group()
    tests = TESTS.read_text(encoding="utf-8")
    selected = [
        re.search(rf"#\[test\]\nfn {case}\(\) \{{.*?\n}}", tests, re.S).group()
        for case in CASES
    ]
    source = "\n".join([
        "extern crate self as semio_framework;",
        f"pub mod kernel {{\n{lifecycle}\n}}",
        scheduler,
        *selected,
    ])
    generated = Path(__file__).resolve().parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    binary = generated / ("pick-schedule.exe" if os.name == "nt" else "pick-schedule")
    subprocess.run(
        ["repo", "tools", "exec", "--light", "rustc", "--",
         "--crate-name", "pick_schedule_check", "--edition=2021", "--test",
         "-o", str(binary), "-"],
        cwd=ROOT, input=source.encode("utf-8"), check=True,
    )
    subprocess.run([str(binary)], cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
