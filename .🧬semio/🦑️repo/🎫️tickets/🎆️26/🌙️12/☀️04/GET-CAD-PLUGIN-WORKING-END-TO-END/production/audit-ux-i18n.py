#!/usr/bin/env python3
"""🌐 Read-only audit of the CAD editor and viewer strings: missing or identical en/de pairs, interaction keys that collide,
and string literals that look user-visible but bypass LocalizedLabel. Prints a report to stdout; writes nothing."""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[8]
ANY = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
EDITOR = ANY / "✏️editor"
VIEWER = ANY / "👁️viewer"
SPECS = ANY / "📚️examples/🖼️assets/🏗️modelDefinitions"
INTERACTION_SPECS = ANY / "🎬️interaction-spec"

NATIVE_PAIR = re.compile(r'native\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*\)')
NATIVE_EN_DE = re.compile(r'native_en\s*"((?:[^"\\]|\\.)*)"\s*,\s*native_de\s*"((?:[^"\\]|\\.)*)"')
STRING_LITERAL = re.compile(r'"((?:[^"\\]|\\.){3,})"')
UI_HINT = re.compile(r"label|text|prompt|notice|title|message|reason|hint|describe|format!|Fault::new|say\(|push_str|subject", re.I)
TECHNICAL = re.compile(r"^(?:[a-z0-9_.:/\-{}#%]+|\s*)$")


def rust_files(*roots):
    for root in roots:
        for path in sorted(root.rglob("*.rs")):
            if "target" in path.parts or "🧪️tests" in path.parts or "🧪" in "".join(path.parts[-6:]) or path.name == "tests.rs":
                continue
            yield path


def rust_test_free_lines(path):
    text = path.read_text(encoding="utf-8")
    in_tests = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.startswith("#[cfg(test)]"):
            in_tests = True
        if not in_tests:
            yield number, line


def audit_rust_pairs():
    findings = []
    for path in rust_files(EDITOR, VIEWER):
        for number, line in rust_test_free_lines(path):
            for pattern in (NATIVE_PAIR, NATIVE_EN_DE):
                for match in pattern.finditer(line):
                    en, de = match.group(1), match.group(2)
                    if not en.strip() or not de.strip():
                        findings.append(("empty", path, number, en, de))
                    elif en == de:
                        findings.append(("identical", path, number, en, de))
    return findings


def audit_rust_hardcoded():
    findings = []
    for path in rust_files(EDITOR, VIEWER):
        for number, line in rust_test_free_lines(path):
            stripped = line.strip()
            if stripped.startswith("//") or "LocalizedLabel::native" in line or "native_en" in line:
                continue
            code = line.split("//", 1)[0]
            if not UI_HINT.search(code):
                continue
            for match in STRING_LITERAL.finditer(code):
                literal = match.group(1)
                if " " in literal and any(c.isalpha() for c in literal) and not TECHNICAL.match(literal):
                    findings.append(("hardcoded", path, number, literal, ""))
    return findings


def walk_labels(node, trail, out):
    if isinstance(node, dict):
        for key, value in node.items():
            if key == "label" and isinstance(value, dict):
                out.append((trail, value))
            walk_labels(value, trail + [key], out)
    elif isinstance(node, list):
        for index, value in enumerate(node):
            walk_labels(value, trail + [str(index)], out)


def audit_spec_labels():
    findings = []
    for path in sorted(SPECS.rglob("*.json")):
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (ValueError, OSError) as error:
            findings.append(("unparseable", path, 0, str(error), ""))
            continue
        labels = []
        walk_labels(data, [], labels)
        for trail, label in labels:
            for flavour, pair in label.items():
                if not isinstance(pair, dict):
                    continue
                en, de = pair.get("en"), pair.get("de")
                where = "/".join(trail) + f"[{flavour}]"
                if en is None or de is None:
                    findings.append(("missing-de" if de is None else "missing-en", path, 0, where, str(pair)))
                elif en.strip() == de.strip():
                    findings.append(("identical", path, 0, where, en))
    return findings


def audit_interaction_keys():
    by_model = defaultdict(list)
    for path in sorted(SPECS.rglob("*.json")):
        if "🕹️interactions" not in path.parts:
            continue
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except ValueError:
            continue
        key = data.get("key")
        model = path.parts[path.parts.index("🏗️modelDefinitions") + 1]
        by_model[model].append((key, data.get("id", path.stem), path))
    findings = []
    for model, entries in by_model.items():
        seen = defaultdict(list)
        for key, identifier, path in entries:
            if not key:
                findings.append(("no-key", path, 0, identifier, model))
            else:
                seen[key.lower()].append(identifier)
        for key, identifiers in seen.items():
            if len(identifiers) > 1:
                findings.append(("key-collision", SPECS / model, 0, key, ", ".join(identifiers)))
    return findings


def audit_spec_text_gaps():
    findings = []
    for path in sorted(INTERACTION_SPECS.rglob("*.json")):
        if "🧪️tests" in path.parts or "🧬️schema" in path.parts:
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if '"prompt"' in line and '"de"' not in line:
                findings.append(("prompt-without-de", path, number, line.strip()[:120], ""))
    return findings


def report(title, findings, limit=60):
    print(f"\n== {title}: {len(findings)} ==")
    for kind, path, number, a, b in findings[:limit]:
        rel = path.relative_to(ROOT) if path.is_absolute() and ROOT in path.parents else path
        print(f"  [{kind}] {rel}:{number}  {a!r}  {b!r}")
    if len(findings) > limit:
        print(f"  ... {len(findings) - limit} more")


def main():
    if not ANY.exists():
        print(f"ANY subset not found under {ROOT}", file=sys.stderr)
        return 1
    report("Rust label pairs: empty or identical en/de", audit_rust_pairs())
    report("Rust literals that look user-visible without LocalizedLabel", audit_rust_hardcoded(), limit=200)
    report("Spec labels: missing or identical en/de", audit_spec_labels(), limit=200)
    report("Interaction keys: missing or colliding within a model", audit_interaction_keys())
    report("Interaction prompts without a de text", audit_spec_text_gaps())
    return 0


if __name__ == "__main__":
    sys.exit(main())
