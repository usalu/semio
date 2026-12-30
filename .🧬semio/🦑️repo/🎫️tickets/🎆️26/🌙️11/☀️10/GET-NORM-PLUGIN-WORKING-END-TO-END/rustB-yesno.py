"""🔘️ Writes the yes/no change into the tree given as the first argument (on top of the whole-number change): InputSpec.yes_no, its refusal of anything but 0 and 1, and the yes/no rows of every norm. Fails on any text it does not find."""
import glob, json, os, re, sys

os.chdir(sys.argv[1])
N = "✏️s/🔌️plugins/📕️norm/"
C = N + "⚖️compliance/🧰️design-case/"
A = N + "📇️registry/🧬️contract/🖥️app-surface/"
F = N + "⚖️compliance/🙅️refusal/"


def read(path):
    return open(path, encoding="utf-8").read()


def write(path, text):
    open(path, "w", encoding="utf-8").write(text)


def edit(path, *pairs):
    text = read(path)
    for old, new in pairs:
        assert text.count(old) == 1, (path, old, text.count(old))
        text = text.replace(old, new)
    write(path, text)


schema = C + "🧬️schema/🔣️.json"
gap = '\n        ' if '"lever": {\n' in read(schema) else ' '
edit(schema, ('"lever": {', '"yesNo": {"type": "boolean", "description": "The number answers yes or no: only 0 and 1 are accepted."},' + gap + '"lever": {'))
edit(C + "🧬️schema/🟦️.ts", ("  whole?: boolean;\n", "  whole?: boolean;\n  yesNo?: boolean;\n"), ("whole: normWireOptional(normWireBoolean), ", "whole: normWireOptional(normWireBoolean), yesNo: normWireOptional(normWireBoolean), "))
edit(C + "🧬️schema/🔗️.graphql", ("  whole: Boolean\n", "  whole: Boolean\n  yesNo: Boolean\n"))
edit(C + "🧬️schema/🛰️.proto", ("  optional bool whole = 15;\n", "  optional bool whole = 15;\n  optional bool yes_no = 16;\n"))

edit(F + "🦀️.rs", ("    /// 🕳️ An input that is not entered.\n", """    /// 🔘️ A yes or no input that holds another number than 0 or 1.
    pub fn yes_no(key: &str) -> Self {
        Self::new("input.yes-no", &[key], "“{label}” must be 0 or 1", "„{label}“ muss 0 oder 1 sein")
    }

    /// 🕳️ An input that is not entered.
"""))

edit(C + "🦀️.rs",
    ("    pub whole: bool,\n", "    pub whole: bool,\n    pub yes_no: bool,\n"),
    ("lever: false, whole: false,", "lever: false, whole: false, yes_no: false,"),
    ("    pub const fn lever(mut self)", "    /// 🔘️ Marks a yes or no answer: only 0 and 1 are accepted.\n    pub const fn yes_no(mut self) -> Self { self.yes_no = true; self }\n    pub const fn lever(mut self)"),
    ("    Fraction { key: String },\n", "    Fraction { key: String },\n    NotYesNo { key: String },\n"),
    ("                } else if row.whole && value.fract() != 0.0 {", "                } else if row.yes_no && *value != 0.0 && *value != 1.0 {\n                    out.push(CaseIssue::NotYesNo { key: key.clone() });\n                } else if row.whole && value.fract() != 0.0 {"),
    ("| CaseIssue::Fraction { key } => (key.as_str(), true),", "| CaseIssue::Fraction { key } | CaseIssue::NotYesNo { key } => (key.as_str(), true),"),
    ("        CaseIssue::UnknownInput { .. } => builder\n", """        CaseIssue::NotYesNo { .. } => {
            let words = crate::Refusal::yes_no(key).copy::<C>(entry.id);
            let (en, de) = row.map_or((key, key), |r| (r.en, r.de));
            builder
                .explanation(loc(&format!("{} The case is not calculated.", words.en), &format!("{} Der Fall wird nicht berechnet.", words.de)))
                .remedy(Remedy::advisory(target, loc(&format!("Enter 0 or 1 for {en}."), &format!("Für {de} 0 oder 1 eingeben."))))
                .build()
        }
        CaseIssue::UnknownInput { .. } => builder
"""),
    ("CaseIssue::OutOfRange { .. } | CaseIssue::Fraction { .. })) {", "CaseIssue::OutOfRange { .. } | CaseIssue::Fraction { .. } | CaseIssue::NotYesNo { .. })) {"),
    ("or a fraction for a count they are", "a fraction for a count or another number than 0 and 1 for a yes or no answer they are"))

edit(C + "🧪️tests/🧫️fixtures/🔣️.json",
    ('"needed": false, "whole": true }\n', '"needed": false, "whole": true },\n    "braced": { "min": 0.0, "max": 1.0, "needed": false, "yesNo": true }\n'),
    ('{ "key": "legs", "value": 4.5, "issue": "outOfRange", "calculates": false }\n', '{ "key": "legs", "value": 4.5, "issue": "outOfRange", "calculates": false },\n    { "key": "braced", "value": 0.0, "issue": "none", "calculates": true },\n    { "key": "braced", "value": 1.0, "issue": "none", "calculates": true },\n    { "key": "braced", "value": 0.5, "issue": "notYesNo", "calculates": false },\n    { "key": "braced", "value": 2.0, "issue": "outOfRange", "calculates": false }\n'))
edit(C + "🔮️oracles/🐍️.py",
    ('        return "outOfRange"\n', '        return "outOfRange"\n    if rule.get("yesNo") and value not in (0, 1):\n        return "notYesNo"\n'),
    ('("outOfRange", "fraction"))', '("outOfRange", "fraction", "notYesNo"))'),
    ('        if row.get("whole"):\n', '        if row.get("yesNo"):\n            assert row["kind"] in ("number", "vector", "series") and row.get("min", 0) == 0 and row.get("max", 1) == 1 and row.get("example", 0) in (0, 1), ident\n        if row.get("whole"):\n'))
edit(C + "🧪️tests/🔬️unit/🦀️.rs",
    ('.range(1.0, 4.0).whole(),\n];', '.range(1.0, 4.0).whole(),\n    InputSpec::number("braced", "Braced", "Ausgesteift", UnitId::One).range(0.0, 1.0).yes_no(),\n];'),
    ('            [CaseIssue::Fraction { .. }] => "fraction",\n', '            [CaseIssue::Fraction { .. }] => "fraction",\n            [CaseIssue::NotYesNo { .. }] => "notYesNo",\n'),
    ("#[test]\nfn a_needed_zero_adds", """#[test]
fn a_half_yes_is_refused_in_both_languages() {
    let mut entered = case("T-01", 200.0, 1.0);
    entered.values = entered.values.with_number("braced", 0.5);
    let found = evaluate_case::<Toy>(&entered, AnnexChoice::En);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].explanation.en, "T-01: “Braced” must be 0 or 1. The case is not calculated.");
    assert_eq!(found[0].explanation.de, "T-01: „Ausgesteift“ muss 0 oder 1 sein. Der Fall wird nicht berechnet.");
}

#[test]
fn a_needed_zero_adds"""))

edit(A + "🗂️design-case-surface/🦀️.rs", ('            help: spec.whole.then_some(FieldLabel::new("Whole number", "Ganze Zahl")),\n', '            help: spec.yes_no.then_some(FieldLabel::new("0 or 1", "0 oder 1")).or(spec.whole.then_some(FieldLabel::new("Whole number", "Ganze Zahl"))),\n'))
tests = A + "🗂️design-case-surface/🧪️tests/🔬️unit/🦀️.rs"
write(tests, read(tests).rstrip("\n") + """

#[test]
fn a_yes_or_no_input_says_in_both_languages_what_it_takes() {
    static ANSWER: InputSpec = InputSpec::number("braced", "Braced", "Ausgesteift", UnitId::One).yes_no();
    let help = input_field_spec(&ANSWER, 0).help.expect("help");
    assert_eq!((help.en, help.de), ("0 or 1", "0 oder 1"));
}
""")

ANSWERS = {
    "en1990": "cantilever crowd",
    "en1991": "alarm heat_detection north_german_lowland offsite_brigade onsite_brigade safe_access smoke_detection sprinkler coast",
    "en1992": "air_entrained approval at_laps beta_computed box brittle_partitions checklist circular cracked decompression dense_reinforcement direct_support fatigue full_discontinuity grout imposed_only inclined isolated narrowing nonlinear_creep_proven precast prestressed prestressed_bonded pure_tension restraint slab special splitting_reinforcement support_dof tension_flange thin_early_age transient welded",
    "en1995": "distributing face_bottom face_left face_right face_top fall_off predrilled restrained series steel_to_timber",
    "en1996": "basement hydrostatic simplified web_shell_ok",
    "en1997": "empirical include_depth seepage stiff",
}
marker = re.compile(r"\(1 = yes\)|\(1\)|1 = satisfied|0 = x, 1 = y")
for norm, keys in ANSWERS.items():
    keys = set(keys.split())
    found = glob.glob(N + f"🗿️artifacts/*{norm}/**/📚️inputs/🔣️.json", recursive=True)
    assert len(found) == 1, (norm, found)
    source, table = found[0], os.path.join(os.path.dirname(found[0]), "🦀️.rs")
    wanted = [r for r in json.loads(read(source))["inputs"] if r["key"] in keys and r["kind"] in ("number", "vector", "series") and marker.search(r["en"])]
    assert not keys - {r["key"] for r in wanted}, (norm, keys - {r["key"] for r in wanted})
    text, code = read(source), read(table)
    for row in wanted:
        key, en, scope = row["key"], json.dumps(row["en"], ensure_ascii=False), json.dumps(row["scope"])
        hits = [m for m in re.finditer(r"\{[^{}]*\}", text) if (lambda o: o.get("key") == key and o.get("scope") == row["scope"] and o.get("kind") == row["kind"])(json.loads(m.group(0)))]
        assert len(hits) == 1, (source, key, scope, len(hits))
        body = hits[0].group(0)
        kind = re.search(r'"kind":\s*"\w+",', body)
        space = re.match(r"\s*", body[kind.end():]).group(0)
        body = re.sub(r'\s*"whole":\s*true,', "", body[:kind.end()] + space + '"yesNo": true,' + body[kind.end():])
        text = text[:hits[0].start()] + body + text[hits[0].end():]
        head = r'InputSpec::%s\(%s, %s, "(?:[^"\\]|\\.)*", UnitId::\w+\)' % (row["kind"], re.escape(json.dumps(key)), re.escape(en))
        places = [m for m in re.finditer(head + r"(?P<rest>(?:\.\w+\([^()]*\))*)", code)]
        places = [m for m in places if (f".scope({scope})" in m.group("rest")) == bool(row["scope"]) and ".yes_no()" not in m.group("rest")]
        assert places, (table, key, scope)
        rest = places[0].group("rest").replace(".whole()", "")
        code = code[:places[0].start("rest")] + ".yes_no()" + rest + code[places[0].end("rest"):]
    write(source, text)
    write(table, code)
    print(norm, len(wanted), "rows yes/no")

edit(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️01/NORM-COMPLETE-VISUAL-EUROCODE-PLUGINS/🧰️scripts/catalogue-bridge-gen-inputs.py",
    ('            elif flag == "W":\n                row["whole"] = True\n', '            elif flag == "W":\n                row["whole"] = True\n            elif flag == "B":\n                row["yesNo"] = True\n'),
    ('        if r.get("whole"): s += ".whole()"\n', '        if r.get("whole"): s += ".whole()"\n        if r.get("yesNo"): s += ".yes_no()"\n'))
