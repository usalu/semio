#!/usr/bin/env python3
"""🧷 Law of derive-conformant mutation kinds: every `SEMANTICS.kind` of a mutation leaf equals the dsl::Mutations derive's to_kebab(variant), otherwise the derive's compile-time assert fails. Usage: python3 -I 🐍️.py"""
import contextlib
import glob
import io
import os
import pathlib
import re
import sys

def to_kebab(name):
    out = ""; ch = list(name)
    for i, c in enumerate(ch):
        if c in "_-":
            if out and not out.endswith("-"): out += "-"
            continue
        if c.isupper():
            p = ch[i-1] if i else None; n = ch[i+1] if i + 1 < len(ch) else None
            b = p is not None and (p.islower() or p.isdigit()) or (p is not None and p.isupper() and n is not None and n.islower())
            if b and not out.endswith("-"): out += "-"
            out += c.lower()
        else: out += c
    return out


def variants():
    assert to_kebab("ChangeActionVK") == "change-action-vk"
    return 0


def digits():
    assert to_kebab("ChangeFloorPsi2") == "change-floor-psi2"
    return 0


def main():
    base = str(pathlib.Path(__file__).resolve().parents[3] / "🗿️artifacts")
    bad = []
    checked = 0
    for art in sorted(os.listdir(base)):
        roots = glob.glob(f"{base}/{art}/**/🧬️schema/🧬️mutations", recursive=True)
        if not roots: continue
        for f in glob.glob(f"{roots[0]}/**/🦀️.rs", recursive=True):
            t = open(f, encoding="utf-8").read()
            for m in re.finditer(r'for (\w+)[^{]*\{\s*const SEMANTICS[^}]*kind: "([^"]+)"', t):
                checked += 1
                if m.group(2) != to_kebab(m.group(1)):
                    bad.append(f"{art}: {m.group(1)} kind {m.group(2)} must be {to_kebab(m.group(1))}")
    for b in bad:
        print(b)
    print(f"kind-kebab: checked {checked} leaves, {len(bad)} mismatches")
    return 1 if bad or not checked else 0


def adapter():
    from semio_repo_test import Adapter, Outcome

    def serve(law):
        def handle(ctx):
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = law()
            if code:
                raise AssertionError(out.getvalue())
            return Outcome({"law": ctx.scenario["id"], "violations": 0})

        return handle

    return Adapter("python").subject("kind-kebab-of-variants", serve(variants)).subject("kind-kebab-keeps-digits", serve(digits)).subject("kind-kebab-of-every-leaf", serve(main))


if __name__ == "__main__":
    sys.exit(main())
