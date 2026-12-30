"""🩹️ Exact-once text edits and new files for the Go removal waves; a script that imports this runs as `python3 -B <script>`, so that no bytecode lands beside it. Without a target nothing is written: `--check` (the default) only reads, `--apply` writes the live tree, `--overlay DIR` writes a copy of every touched file into DIR, `--base DIR` reads files found there first."""
import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPOSITORY = next(p for p in HERE.parents if (p / "🧰️framework").is_dir())
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"


def arguments(*positional, base=False):
    """🚩️ The command line of a patch script: one explicit target or none; anything unknown is refused."""
    parser = argparse.ArgumentParser(allow_abbrev=False, usage=f"python3 -B {Path(sys.argv[0]).name} [--check | --apply | --overlay DIR]" + (" [--base DIR]" if base else "") + "".join(f" <{name}>" for name in positional))
    target = parser.add_mutually_exclusive_group()
    target.add_argument("--check", action="store_true", help="read only (default) / nur lesen (Standard)")
    target.add_argument("--apply", action="store_true", help="write the live tree / in den Arbeitsbaum schreiben")
    target.add_argument("--overlay", type=Path, metavar="DIR", help="write copies into DIR / Kopien nach DIR schreiben")
    if base:
        parser.add_argument("--base", type=Path, metavar="DIR", help="read files of DIR first / Dateien aus DIR zuerst lesen")
    for name in positional:
        parser.add_argument(name)
    return parser.parse_args()


class Patch:
    """🧵️ Collects every change in memory and writes only when all of them match."""

    def __init__(self, *positional):
        self.args = arguments(*positional, base=True)
        self.changed = {}

    def read(self, name):
        if name in self.changed:
            return self.changed[name]
        base = self.args.base
        return (base / name if base and (base / name).exists() else REPOSITORY / name).read_text(encoding="utf-8")

    def edit(self, name, old, new, gone=None):
        text = self.read(name)
        hits = text.count(old)
        if not hits and gone and gone not in text:
            return
        if hits != 1:
            raise SystemExit(f"{name}: expected {old!r} once, found {hits}")
        self.changed[name] = text.replace(old, new)

    def cut(self, name, pattern, new="", gone=None):
        before = self.read(name)
        text, hits = re.subn(pattern, lambda match: new, before, flags=re.S | re.M)
        if not hits and gone and gone not in before:
            return
        if hits != 1:
            raise SystemExit(f"{name}: expected {pattern!r} once, found {hits}")
        self.changed[name] = text

    def files(self, folder):
        for source in sorted((HERE / folder).rglob("*")):
            if source.is_file() and "__pycache__" not in source.parts:
                name = source.relative_to(HERE / folder).as_posix()
                if (REPOSITORY / name).exists() or (self.args.base and (self.args.base / name).exists()):
                    raise SystemExit(f"{name}: exists already")
                self.changed[name] = source.read_text(encoding="utf-8")

    def finish(self):
        root = REPOSITORY if self.args.apply else self.args.overlay
        if root is None:
            print(f"would change {len(self.changed)} files")
            return
        for name, text in self.changed.items():
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        print(f"changed {len(self.changed)} files")
