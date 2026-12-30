# -*- coding: utf-8 -*-
"""🧽️ Replaces fixed build and test status sentences in the norm READMEs by a pointer to how the tests run; dry without `--go <norm>…`."""
import json, pathlib, re, sys

ROOT = pathlib.Path(__file__).parents[8] / "✏️s/🔌️plugins/📕️norm/🗿️artifacts"

def pointer(n, german):
    head = ("Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier; sie laufen mit" if german
            else "The state of the tests changes with every run and is not written here; run them with")
    return f"{head} `repo run @semio-tech/norm-{n}-rs:test` (Rust) {'und' if german else 'and'} `repo run @semio-tech/norm-{n}:test` (TypeScript)."

def block(n, first, last, german):
    return (re.escape(first) + ".*?" + re.escape(last), pointer(n, german))

def plain(old, new):
    return (re.escape(old), new)

EDITS = {
    "en1991": [plain("(specification and oracle, not yet run)", "(specification and oracle)"), plain("(Spezifikation und Orakel, noch nicht ausgeführt)", "(Spezifikation und Orakel)")],
    "en1992": [block("en1992", "TypeScript tests pass and the schema twins show no drift", "has not been checked or tested yet.", False),
               plain("(hand values from the specification, Rust tests not yet run)", "(hand values from the specification)"),
               plain("(Handwerte aus der Spezifikation, Rust-Tests noch nicht ausgeführt)", "(Handwerte aus der Spezifikation)")],
    "en1993": [block("en1993", "As of 2026-12-23 the current Rust code", "(E01 to E15 and the second pass).", False),
               block("en1993", "Stand 22.12.2026 ist der aktuelle Rust-Code", "(E01 bis E15 und zweiter Durchgang).", True)],
    "en1994": [plain("Written, not yet compiled or run (audits of 2026-11-02).", pointer("en1994", False)),
               plain("Geschrieben, noch nicht kompiliert oder ausgeführt (Berichte vom 02.11.2026).", pointer("en1994", True))],
    "en1995": [block("en1995", "As of 2026-12-22: the TypeScript tests", "no test run yet.", False),
               block("en1995", "Stand 22.12.2026: Die TypeScript-Tests", "seine Tests liefen noch nicht.", True),
               plain("(specification, tests not yet run)", "(specification)"), plain("(Spezifikation, Tests noch nicht ausgeführt)", "(Spezifikation)")],
    "en1996": [block("en1996", "As of 2026-12-23 446 Rust tests", "in their own test host.", False),
               block("en1996", "Stand 23.12.2026 sind 446 Rust-Tests", "noch nicht gelaufen.", True)],
    "en1998": [block("en1998", "Partial. The TypeScript twins", "not a proven run.", False),
               block("en1998", "Teilweise. Die TypeScript-Zwillinge", "keinen belegten Lauf.", True),
               plain("(Rust tests not yet run)", ""), plain("(Rust-Tests noch nicht ausgeführt)", "")],
}

go = sys.argv[sys.argv.index("--go") + 1:] if "--go" in sys.argv else []
for n, edits in EDITS.items():
    folder, = (p for p in ROOT.iterdir() if p.name.endswith(n))
    project, = (json.loads(p.read_text(encoding="utf8"))["name"] for p in [folder / "📦️packages/🦀️rust/📋️project.json"])
    assert project == f"@semio-tech/norm-{n}-rs" and json.loads((folder / "📦️packages/🟦️typescript/📋️project.json").read_text(encoding="utf8"))["name"] == f"@semio-tech/norm-{n}", (n, project)
    text = (folder / "README.md").read_text(encoding="utf8")
    for pattern, new in edits:
        text, count = re.subn(pattern, lambda _: new, text)
        assert count >= 1, (n, pattern)
        text = text.replace("Reference values :", "Reference values:").replace("Referenzwerte :", "Referenzwerte:")
    if n in go:
        (folder / "README.md").write_text(text, encoding="utf8")
        print("written", n)
    elif not go:
        print("ok", n)
