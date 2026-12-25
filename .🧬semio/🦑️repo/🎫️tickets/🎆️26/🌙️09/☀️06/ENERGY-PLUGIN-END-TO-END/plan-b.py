"""Writes ~/.frz/energy-plan-b: the Cargo configuration of the given sealed tree with one row each for energy's mutation aggregate and its hub crate, opt-level 1 and 64 code generation
units, as BIM keeps its large crates within the unit memory grant (see mutations-plan-b.md), and the list file beside it. usage: python3 -I plan-b.py <sealed tree>"""
import os, sys
F = ".cargo/config.toml"
NAMES = ["semio-hub-energy", "semio-s-artifact-energy-model-mutations"]
ROW = "# 🧬️ Keep the large energy crates' code generation within the unit memory grant.\n" + "".join(f"[profile.dev.package.{name}]\nopt-level = 1\ncodegen-units = 64\n\n" for name in NAMES)
ANCHOR = "[profile.dev.package.semio-s-artifact-bim-model-values]\nopt-level = 1\ncodegen-units = 64\n\n"
base, out = sys.argv[1], os.path.expanduser("~/.frz/energy-plan-b")
text = open(os.path.join(base, F), encoding="utf-8").read()
assert text.count(ANCHOR) == 1 and not any(f"package.{name}]" in text for name in NAMES)
os.makedirs(os.path.join(out, ".cargo"), exist_ok=True)
open(os.path.join(out, F), "w", encoding="utf-8").write(text.replace(ANCHOR, ANCHOR + ROW))
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "plan-b.list"), "w", encoding="utf-8").write(F + "\n")
