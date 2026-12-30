#!/usr/bin/env python3
"""Writes and checks the drafts of the typed refusals of EN 1995: en1995-refusal-texts.json (for rustB-refusal-apply.py) and refusals-en1995.md. Every literal, line, input key and variable is checked against the code and the input vocabulary.
Usage: python3 -I en1995-refusal-texts.py"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
KERNEL = SCHEMA + "/⚖️kernel/"
X, F, C, K, P, V, S, B, L, M = "🧱️cross-sections/🦀️.rs", "🔥️fire/🦀️.rs", "⚖️kernel/🔩️connections/🦀️.rs", "📇️catalogue/🦀️.rs", "🧩️components/🦀️.rs", "🪚️varying-sections/🦀️.rs", "🛋️serviceability/🦀️.rs", "⚖️kernel/🌉️bridges/🦀️.rs", "⚖️kernel/📐️stability/🦀️.rs", "⚖️kernel/🦀️.rs"
MISSING = ("The input “{label}” is missing", "Die Eingabe „{label}“ fehlt")
ANY = ("Enter at least one of these: {label}", "Mindestens eine dieser Eingaben angeben: {label}")
OFFER = lambda v: ("“{%s}” is not offered for “{label}”{offers}" % v, "„{%s}“ wird für „{label}“ nicht angeboten{offers}" % v)
def row(old, sites, code, keys, text, note=""):
    return dict(old=old, sites=sites, code=code, keys=keys, en=text[0], de=text[1], note=note)

ROWS = [
    row("missing input {key}", [(K, "n"), (K, "s")], "input.missing", ["{key}"], MISSING, "same as `Refusal::missing(key)`"),
    row("input {key} must be a whole number", [(K, "n")], "input.whole-number", ["{key}"], ("“{label}” must be a whole number", "„{label}“ muss eine ganze Zahl sein"), "classes and counts of `WHOLE_INPUTS`"),
    row("missing input duration", [(M, "parse_load_duration")], "input.not-offered", ["duration"], OFFER("s"), "today it says missing, but the class is entered and unknown"),
    row("missing input category", [(K, "psi_2")], "input.missing-any", ["category", "psi_2"], ANY),
    row("unknown ψ category {category}", [(K, "psi_2")], "input.not-offered", ["category"], OFFER("category")),
    row("unknown catalogue entry {entry_id}", [(K, "evaluate_outcomes")], "catalogue.unknown-entry", [], ("There is no catalogue entry {entry_id}", "Den Katalogeintrag {entry_id} gibt es nicht"), "no entry, so no input and no label"),
    row("k_mod not allowed for service class", [(K, "entered_kmod")], "value.k-mod-not-given", ["sc"], ("The standard gives no k_mod for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an")),
    row("k_mod not allowed for service class", [(X, "t02")], "value.k-mod-not-given", ["sc"], ("The standard gives no k_mod for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an")),
    row("k_mod not allowed for service class", [(C, "connection_kmod")], "value.k-mod-not-given", ["sc", "class_2"], ("The standard gives no k_mod for the material of member 2 in the entered service class", "Für den Werkstoff von Bauteil 2 gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an")),
    row("k_def not allowed", [(X, "t04")], "value.k-def-not-given", ["material", "sc"], ("The standard gives no k_def for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_def an")),
    row("k_def not allowed", [(S, "deflection_probe")], "value.k-def-not-given", ["sc"], ("The standard gives no k_def for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_def an")),
    row("unknown γM material", [(K, "load")], "value.gamma-m-not-given", ["class"], ("The standard gives no partial factor γ_M for the material of this strength class", "Für den Werkstoff dieser Festigkeitsklasse gibt die Norm keinen Teilsicherheitsbeiwert γ_M an")),
    row("unknown strength class {class}", [(K, "graded")], "input.not-offered", ["class"], OFFER("class")),
    row("unknown strength class {class}", [(X, "t01"), (X, "t02"), (X, "t05")], "input.not-offered", ["class"], OFFER("class")),
    row("unknown strength class {class}", [(C, "connection_kmod")], "input.not-offered", ["class_2"], OFFER("class")),
    row("unknown strength class for {class}", [(C, "density")], "value.class-without-density", ["{class}"], ("No density is known for the entry under “{label}”{offers}", "Für die Angabe unter „{label}“ ist keine Rohdichte bekannt{offers}"), "`class` is the input key here (`class` or `class_2`), declared by T-70 to T-73"),
    row("unknown lamella class", [(F, "t107"), (P, "t97")], "value.lamination-class", ["class"], ("The strength class of the laminations does not exist{offers}", "Die Festigkeitsklasse der Lamellen gibt es nicht{offers}")),
    row("missing input b and h (or area, i_y, w_y)", [(K, "load")], "input.no-cross-section", ["b", "h"], ("The cross-section has no area; enter values greater than 0 for: {label}", "Der Querschnitt hat keine Fläche; Werte größer als 0 angeben für: {label}"), "today it says missing, but both are entered and one is 0 or negative; `area`, `i_y`, `w_y` are not declared by these entries"),
    row("unknown material {material}", [(X, "t03")], "value.gamma-m-not-given", ["material"], ("The standard gives no partial factor γ_M for the material {material}", "Für den Werkstoff {material} gibt die Norm keinen Teilsicherheitsbeiwert γ_M an")),
    row("input v_point must lie within 0 to v", [(X, "t15")], "input.inconsistent", ["v_point", "v"], ("The shear force at the support must not exceed the design shear force", "Die Querkraft am Auflager darf die Bemessungsquerkraft nicht überschreiten")),
    row("input v must not be negative", [(X, "t15")], "input.negative", ["v"], ("“{label}” must not be negative", "„{label}“ darf nicht negativ sein")),
    row("missing input l", [(L, "ltb_length")], "input.missing-any", ["l", "lef"], ANY, "both the span and the effective length are missing here"),
    row("the moment line of the member is unknown: give the span l and the load case", [(V, "taper_probe")], "input.moment-line", ["l", "load_case"], ("The moment along the member is unknown; enter the span and a load case with a known moment line", "Der Momentenverlauf des Bauteils ist unbekannt; die Spannweite und einen Lastfall mit bekannter Momentenlinie angeben"), "by hand: `let unknown` is used by two `ok_or`; make it a closure `let unknown = || Refusal::new(..)` and call `ok_or_else(unknown)`"),
    row("notch geometry requires 0 < h_ef/h ≤ 1 and x ≥ 0", [(V, "notch_probe")], "input.notch", ["h_ef", "h", "x"], ("The effective depth must be greater than 0 and at most the depth, and the notch offset must not be negative", "Die wirksame Höhe muss größer als 0 und höchstens so groß wie die Höhe sein, und der Ausklinkungsabstand darf nicht negativ sein")),
    row("load case {case} only defines a moment line", [(S, "deflections")], "value.no-deflection", ["load_case"], ("For the load case {case} there is only a moment line and no deflection; choose a single-span or cantilever load case", "Für den Lastfall {case} gibt es nur eine Momentenlinie und keine Durchbiegung; einen Lastfall für einen Einfeld- oder Kragträger wählen")),
    row("unknown charring material", [(F, "class_rates")], "value.no-charring-rate", ["class"], ("No charring rate is known for the material of this strength class", "Für den Werkstoff dieser Festigkeitsklasse ist keine Abbrandrate bekannt")),
    row("unknown charring material", [(F, "case_rates")], "value.no-charring-rate", ["char_material"], ("No charring rate is known for this material{offers}", "Für diesen Werkstoff ist keine Abbrandrate bekannt{offers}")),
    row("missing input m_fi, n_c_fi or n_t_fi", [(F, "fire_utilisation"), (F, "reduced_utilisation")], "input.missing-any", ["m_fi", "n_c_fi", "n_t_fi"], ANY),
    row("missing input n_layers", [(F, "t107"), (P, "t97")], "input.out-of-range", ["n_layers"], ("“{label}” must be at least 1", "„{label}“ muss mindestens 1 sein"), "today it says missing, but it is entered as 0"),
    row("missing input a1, a2, a3t, a3c, a4t or a4c", [(C, "t74")], "input.missing-any", ["a1", "a2", "a3t", "a3c", "a4t", "a4c"], ANY),
    row("missing input f_90_ed or a_net_t, a_net_v and f_ed", [(C, "t78")], "input.missing-any", ["f_90_ed", "a_net_t", "a_net_v", "f_ed"], ("Enter the force perpendicular to the grain for splitting, or both net areas and the design force for block shear", "Für das Aufspalten die Kraft quer zur Faser angeben oder für das Blockscherversagen beide Nettoflächen und die Bemessungskraft")),
    row("missing input rho_m1", [(C, "t83")], "input.missing", ["rho_m1"], MISSING, "same as `Refusal::missing(\"rho_m1\")`"),
    row("missing input f_f_rd, b_i, h, s or f_d, l_dia, q_v_rd", [(P, "t94")], "input.missing-any", ["f_f_rd", "b_i", "h", "s", "f_d", "l_dia", "q_v_rd"], ("For a wall, enter the fastener capacity, the panel width, the height and the fastener spacing; for a floor or roof, enter the diaphragm force, length and shear capacity", "Für eine Wand die Tragfähigkeit des Verbindungsmittels, die Tafelbreite, die Höhe und den Verbindungsmittelabstand angeben; für eine Decke oder ein Dach Scheibenkraft, Scheibenlänge und Schubtragfähigkeit")),
    row("unknown system {system}", [(P, "t98")], "input.not-offered", ["system"], OFFER("system")),
    row("missing input ds1 and n1", [(B, "t121")], "input.missing", ["ds1", "n1"], ("Enter at least one load block with its stress range and number of cycles", "Mindestens einen Lastblock mit Spannungsschwingbreite und Lastspielzahl angeben")),
    row("missing input span_m, ds1, sigma_p_0 or f_v_rk", [(B, "t124")], "input.missing-any", ["span_m", "ds1", "sigma_p_0", "f_v_rk"], ("Enter the values of at least one bridge check; each check starts with one of these: {label}", "Die Werte mindestens eines Brückennachweises angeben; jeder Nachweis beginnt mit einer dieser Eingaben: {label}")),
]
OWNED = {(old, name): f"{owner}::{name}" for owner, pairs in {
    "Case": [("missing input {key}", "n"), ("missing input {key}", "s"), ("input {key} must be a whole number", "n"), ("missing input category", "psi_2"), ("unknown ψ category {category}", "psi_2")],
    "Mat": [("unknown γM material", "load"), ("unknown strength class {class}", "graded")],
    "Sec": [("missing input b and h (or area, i_y, w_y)", "load")],
}.items() for old, name in pairs}
UNREACHED = {("T-73", "class_2"): "`connection_kmod` returns before member 2: every configuration of T-73 is steel to timber"}
HAND = [(K, "choice", "{key} must be {} or {last}", "`Err(Refusal::not_offered(key, entered))`; the script cannot place a `format!` with arguments")]

sources = [os.path.join(d, f) for d, _, fs in os.walk(SCHEMA) for f in fs if f.endswith(".rs") and "🧪️tests" not in d]
declared, vocabulary = {}, set()
for path in sources:
    text = open(path, encoding="utf-8").read()
    declared.update({m[1]: set(re.findall(r'"([^"]+)"', m[2])) for m in re.finditer(r'Entry \{ id: "([^"]+)".*?inputs: &\[(.*?)\], eval', text)})
    if path.endswith("📚️inputs/🦀️.rs"):
        vocabulary = set(re.findall(r'InputSpec::\w+\("([^"]+)"', text))

def literals(path):
    found, name = [], ""
    for number, line in enumerate(open(path, encoding="utf-8").read().split("\n"), 1):
        head = re.match(r"\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)", line)
        name = head[1] if head else name
        found.append((number, name, line))
    return found

def functions():
    """Qualified name (`Type::name` or `name`) and body of every kernel function."""
    found = {}
    for path in sources:
        if not path.startswith(KERNEL): continue
        owner, name = "", None
        for line in open(path, encoding="utf-8").read().split("\n"):
            block = re.match(r"impl(?:<[^>]*>)? (\w+)", line)
            if block: owner = block[1]
            if line == "}": owner, name = ("" if name is None or "::" in name else owner), None
            head = re.match(r"(\s*)(?:pub(?:\([a-z]+\))? )?(?:const )?fn (\w+)", line)
            if head: name = f"{owner}::{head[2]}" if head[1] and owner else head[2]
            if name: found[name] = found.get(name, "") + line.replace("Self::", f"{owner}::" if owner else "Self::") + "\n"
    return found

BODIES = functions()
EVALUATORS = {m[1]: m[2] for path in sources for m in re.finditer(r'Entry \{ id: "([^"]+)".*?eval: (\w+)', open(path, encoding="utf-8").read())}

def reached(name, seen):
    if name in seen or name not in BODIES: return seen
    seen.add(name)
    body = BODIES[name]
    for other in BODIES:
        called = re.search(r"\b" + other + r"\(", body) if "::" in other else re.search(r"(?<![.:\w])" + other + r"\b", body.split("\n", 1)[1])
        if called or (other.startswith("Case::") and re.search(r"\bc\." + other[6:] + r"\(", body)): reached(other, seen)
    return seen

REACHED = {entry: reached(name, set()) for entry, name in EVALUATORS.items()}

problems, placed, out, table = [], set(), [], []
for r in ROWS:
    sites = []
    names = {OWNED.get((r["old"], function), function) for _, function in r["sites"]}
    r["entries"] = [e for e, seen in REACHED.items() if seen & names]
    for file, function in r["sites"]:
        paths = [p for p in sources if p.endswith("/" + file)]
        if len(paths) != 1:
            problems.append(f"{file}: {len(paths)} files"); continue
        hits = [n for n, name, line in literals(paths[0]) if name == function and '"' + r["old"] + '"' in line]
        if len(hits) != 1:
            problems.append(f"{file} {function} {r['old']}: {len(hits)} hits"); continue
        sites.append({"file": file, "line": hits[0]}); placed.add((paths[0], hits[0]))
    for key in r["keys"]:
        if not key.startswith("{"):
            if key not in vocabulary: problems.append(f"{key} is not in the vocabulary")
            problems += [f"{e} does not declare {key} ({r['old']})" for e in r["entries"] if key not in declared[e] and (e, key) not in UNREACHED]
    if not r["entries"] and r["code"] != "catalogue.unknown-entry": problems.append(f"no entry reaches {r['old']}")
    holes = lambda s: sorted(set(re.findall(r"\{(\w+)\}", s)))
    if holes(r["en"]) != holes(r["de"]): problems.append(f"placeholders differ: {r['old']}")
    extra = set(holes(r["en"])) - {"label", "offers", "unit"} - set(holes(r["old"]))
    if extra - {"s"}: problems.append(f"unknown variable {extra}: {r['old']}")
    r["reach"] = len(r["entries"])
    out.append({"old": r["old"], "code": r["code"], "keys": r["keys"], "en": r["en"], "de": r["de"], "sites": sites, **({"note": r["note"]} if r["note"] else {})})
    table.append("| " + " | ".join(["<br>".join(f"`{s['file'].replace('/🦀️.rs', '')}:{s['line']}`" for s in sites), f"`{r['code']}`", ", ".join(f"`{k}`" for k in r["keys"]) or "–", r["en"], r["de"], r["note"]]) + " |")
for path in sources:
    if not path.startswith(KERNEL): continue
    for number, name, line in literals(path):
        if re.search(r'Err\((?:format!\()?"|ok_or(?:_else)?\((?:\|\| )?(?:format!\()?"', line) and (path, number) not in placed and not any(path.endswith("/" + f) and name == n for f, n, _, _ in HAND):
            problems.append(f"no draft for {os.path.relpath(path, KERNEL)}:{number} {line.strip()[:90]}")

json.dump(out, open(f"{HERE}/en1995-refusal-texts.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
sites = sum(len(r["sites"]) for r in out)
open(f"{HERE}/refusals-en1995.md", "w", encoding="utf-8").write(f"""# EN 1995: drafts of the typed refusals (2026-12-23)

Drafts only; nothing in the code changes by them. {len(out)} texts at {sites} places, plus {len(HAND)} by hand. Data for `rustB-refusal-apply.py`: `en1995-refusal-texts.json`; both files are written and checked by `en1995-refusal-texts.py` (literal, line, declared input keys, variables, equal placeholders, no refusal left out). Files are below `🧬️schema/⚖️kernel`. `{{label}}`, `{{offers}}` and `{{unit}}` as in `refusal-type-guide-2026-12-23.md`.

| File:line | Code | Fields | English | German | Note |
|---|---|---|---|---|---|
""" + "\n".join(table) + "\n\n## By hand\n\n" + "\n".join(f"- `{f.replace('/🦀️.rs', '')}`, `{n}`: \"{old}\" becomes {how}." for f, n, old, how in HAND) + """
- `📇️catalogue`, `evaluate_case`: the own remedy code goes, that is `REFUSED_INPUTS`, `refused_inputs` and the `Err(reason)` arm; `refusal.row::<En1995Cases>(base, e.id, Some(&case.id))` replaces them.
- `📐️stability` and `🧱️cross-sections` keep their evaluators; only the signatures change.

## Tests that read the reason text

In `🧬️schema/🧪️tests/⚖️compliance/🦀️.rs`: `a_refused_case_is_explained_in_both_languages_and_names_its_inputs`, `a_tapered_beam_is_governed_at_the_section_of_its_moment_line_and_not_at_midspan`, the T-104 check of "missing input beta_n" and the two loops over refused choices. They then read `code` and `fields`.
""")
for r in ROWS: print(r["reach"], r["old"][:44], r["keys"], "" if r["reach"] > 8 else r["entries"])
print(f"{len(out)} texts, {sites} places, {len(problems)} problems"); print("\n".join(problems)); sys.exit(bool(problems))
