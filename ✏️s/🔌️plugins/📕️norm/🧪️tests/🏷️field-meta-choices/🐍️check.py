#!/usr/bin/env python3
"""🏷️ Field-meta choice witness: every choice token of a properties-panel picker must be a member of the schema enum the field edits, every enum member must be offered, and the text of a choice must reach a number or yes/no field as a number or a flag.

Usage: python3 -I 🐍️check.py [--artifact en1995 ...] [--verbose] | --self-check
Tables are read wherever they stand: constants, entries and `match` arms, in any folder of a norm. Exit code 1 when a norm has no readable table, a token is no enum member, an enum member has no choice, a number or yes/no field would receive text, or a generated table differs from the one `🐍️generate.py` renders (tokens and EN/DE labels from the schema options).
"""
import json, os, sys
sys.dont_write_bytecode = True
import importlib.util
_spec = importlib.util.spec_from_file_location("choices", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🐍️choices.py"))
c = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(c)


def judge(key, text, schemas, clearing, converted, verbose):
    """⚖️ Compares every choice table of one file with the schema enums of its fields."""
    problems, seen, plain = [], 0, 0
    tables, unowned = c.parse_meta(text)
    problems += [f"[{key}] line {line}: choice table without a readable field" for line in unowned]
    for table in tables:
        rows, name = table.rows, table.name
        tokens = [r[0] for r in rows]
        if not rows:
            problems.append(f"[{key}] {name}: choice table without a readable row")
        for path in dict.fromkeys(p for key_path in table.paths for p in c.targets(key_path, text, tables, schemas)):
            enum = next((n for n in (c.enum_node(d, c.norm_path(path)) for d in schemas) if n), None)
            seen += 1
            kind = c.scalar_kind(schemas, c.norm_path(path))
            if kind:
                unread = [t for t in tokens if not c.is_token(kind, t) and t != clearing.get(c.field_of(path))]
                if unread:
                    problems.append(f"[{key}] {path} ({name}): the field stores a {kind}, but these choices are none {unread}")
                if kind not in converted:
                    problems.append(f"[{key}] {path} ({name}): the picker sends text, the field stores a {kind}, and setField does not convert it, so every choice is refused")
            if enum is None:
                plain += 1
                if verbose:
                    print(f"[{key}] note: {path} ({name}) has no schema enum")
                continue
            stand_in = clearing.get(c.field_of(path)) if None in enum["enum"] else None
            members = [m for m in enum["enum"] if m is not None]
            expected = ([stand_in] if stand_in else []) + members
            bad = [t for t in tokens if t not in expected]
            missing = [e for e in (enum["enum"] if not stand_in else expected) if e not in tokens]
            if bad or missing:
                problems.append(f"[{key}] {path} ({name}): tokens not in the enum {bad}; enum members without choice {missing}")
            elif tokens != expected:
                problems.append(f"[{key}] {path} ({name}): choice order differs from the enum {expected}")
            elif c.expected_rows(enum, rows, stand_in)[0] != rows:
                problems.append(f"[{key}] {path} ({name}): labels differ from the schema options (run 🐍️generate.py)")
    return problems, seen, plain


def check(key, root, verbose):
    problems, seen, plain = [], 0, 0
    schemas, clearing, converted = c.load_schemas(root), c.sentinels(root), c.conversions()
    for meta in c.meta_files(root):
        found, fields, strings = judge(key, open(meta, encoding="utf-8").read(), schemas, clearing, converted, verbose)
        problems, seen, plain = problems + found, seen + fields, plain + strings
    if schemas and not seen:
        problems.append(f"[{key}] no choice table found: the check would pass without looking")
    return problems, seen, plain


def self_check():
    """🧫️ Judges the written cases, so that every table form a norm may use is proven to be read."""
    wrong = 0
    cases = json.load(open(os.path.join(c.HERE, "🧫️cases", "🔣️.json"), encoding="utf-8"))
    for case in cases:
        rules = "\n".join(case.get("rules", []))
        found = [p.split("] ", 1)[1] for p in judge("case", "\n".join(case["source"]), [case["schema"]], {**case.get("clearing", {}), **c.clearing_of(rules)}, c.conversions_of("\n".join(case.get("resolver", []))), False)[0]]
        if found != case["problems"]:
            wrong += 1
            print(f"{case['name']}: {found}")
    print(f"cases={len(cases)} wrong={wrong}")
    return 1 if wrong else 0


def main():
    args = sys.argv[1:]
    if "--self-check" in args:
        return self_check()
    only = {args[i + 1] for i, a in enumerate(args) if a == "--artifact"}
    total, found = 0, []
    for key, root in c.artifact_dirs(only):
        problems, seen, plain = check(key, root, "--verbose" in args)
        total += seen
        found += problems
        print(f"[{key}] choice fields={seen} schema-string fields={plain} mismatches={len(problems)}")
    for p in found:
        print(p)
    print(f"choices={total} mismatches={len(found)}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
