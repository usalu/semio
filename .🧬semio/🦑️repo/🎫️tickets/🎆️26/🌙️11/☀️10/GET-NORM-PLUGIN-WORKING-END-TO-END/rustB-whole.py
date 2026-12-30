"""🔢️ Writes the whole-number change into the tree given as the first argument: InputSpec.whole, its refusal, the counts of every norm, and whole-only edits of counts. Fails on any text it does not find."""
import glob, json, os, re, sys

os.chdir(sys.argv[1])
N = "✏️s/🔌️plugins/📕️norm/"
C = N + "⚖️compliance/🧰️design-case/"
A = N + "📇️registry/🧬️contract/🖥️app-surface/"
touched = []


def read(path):
    return open(path, encoding="utf-8").read()


def write(path, text):
    open(path, "w", encoding="utf-8").write(text)
    touched.append(path)


def edit(path, *pairs):
    text = read(path)
    for old, new in pairs:
        assert text.count(old) == 1, (path, old, text.count(old))
        text = text.replace(old, new)
    write(path, text)


edit(C + "🧬️schema/🔣️.json", ('"lever": {', '"whole": {\n          "type": "boolean",\n          "description": "The number is a count or a class: a fraction is refused."\n        },\n        "lever": {') if '"lever": {\n' in read(C + "🧬️schema/🔣️.json") else ('"lever": {', '"whole": {"type": "boolean", "description": "The number is a count or a class: a fraction is refused."}, "lever": {'))
edit(C + "🧬️schema/🟦️.ts", ("  lever?: boolean;\n", "  lever?: boolean;\n  whole?: boolean;\n"), ("lever: normWireOptional(normWireBoolean), ", "lever: normWireOptional(normWireBoolean), whole: normWireOptional(normWireBoolean), "))
edit(C + "🧬️schema/🔗️.graphql", ("  lever: Boolean\n", "  lever: Boolean\n  whole: Boolean\n"))
edit(C + "🧬️schema/🛰️.proto", ("  repeated InputChoice choices = 14;\n", "  repeated InputChoice choices = 14;\n  optional bool whole = 15;\n"))

core = C + "🦀️.rs"
edit(core,
    ("    pub lever: bool,\n", "    pub lever: bool,\n    pub whole: bool,\n"),
    ("needed: false, lever: false,", "needed: false, lever: false, whole: false,"),
    ("    pub const fn lever(mut self)", "    /// 🔢️ Marks a count or a class: a fraction is refused.\n    pub const fn whole(mut self) -> Self { self.whole = true; self }\n    pub const fn lever(mut self)"),
    ("    Zero { key: String },\n", "    Zero { key: String },\n    Fraction { key: String },\n"),
    ("                } else if row.needed && *value == 0.0 {", "                } else if row.whole && value.fract() != 0.0 {\n                    out.push(CaseIssue::Fraction { key: key.clone() });\n                } else if row.needed && *value == 0.0 {"),
    ("CaseIssue::OutOfRange { key, .. } | CaseIssue::Zero { key } => (key.as_str(), true),", "CaseIssue::OutOfRange { key, .. } | CaseIssue::Zero { key } | CaseIssue::Fraction { key } => (key.as_str(), true),"),
    ("        CaseIssue::UnknownInput { .. } => builder\n", """        CaseIssue::Fraction { .. } => {
            let words = crate::Refusal::whole_number(key).copy::<C>(entry.id);
            let (en, de) = row.map_or((key, key), |r| (r.en, r.de));
            builder
                .explanation(loc(&format!("{} The case is not calculated.", words.en), &format!("{} Der Fall wird nicht berechnet.", words.de)))
                .remedy(Remedy::advisory(target, loc(&format!("Enter a whole number for {en}."), &format!("Für {de} eine ganze Zahl eingeben."))))
                .build()
        }
        CaseIssue::UnknownInput { .. } => builder
"""),
    ("    if issues.iter().any(|issue| matches!(issue, CaseIssue::OutOfRange { .. })) {", "    if issues.iter().any(|issue| matches!(issue, CaseIssue::OutOfRange { .. } | CaseIssue::Fraction { .. })) {"),
    ("with an input outside its range they are", "with an input outside its range or a fraction for a count they are"))

fixture = C + "🧪️tests/🧫️fixtures/🔣️.json"
edit(fixture,
    ('"settlement": { "min": 0.0, "max": 500.0, "needed": true }\n', '"settlement": { "min": 0.0, "max": 500.0, "needed": true },\n    "legs": { "min": 1.0, "max": 4.0, "needed": false, "whole": true }\n'),
    ('{ "key": "settlement", "value": 500.0, "issue": "none", "calculates": true }\n', '{ "key": "settlement", "value": 500.0, "issue": "none", "calculates": true },\n    { "key": "legs", "value": 2.0, "issue": "none", "calculates": true },\n    { "key": "legs", "value": 2.9, "issue": "fraction", "calculates": false },\n    { "key": "legs", "value": 4.5, "issue": "outOfRange", "calculates": false }\n'))
edit(C + "🔮️oracles/🐍️.py",
    ('        return "outOfRange"\n', '        return "outOfRange"\n    if rule.get("whole") and value != int(value):\n        return "fraction"\n'),
    ('(found, found != "outOfRange")', '(found, found not in ("outOfRange", "fraction"))'),
    ('        if row["kind"] in ("number", "vector", "series"):\n', '        if row.get("whole"):\n            assert row["kind"] in ("number", "vector", "series") and all(float(row[k]).is_integer() for k in ("min", "max", "example") if k in row), ident\n        if row["kind"] in ("number", "vector", "series"):\n'))
edit(C + "🧪️tests/🔬️unit/🦀️.rs",
    ('    InputSpec::text("note", "Note", "Notiz"),\n];', '    InputSpec::text("note", "Note", "Notiz"),\n    InputSpec::number("legs", "Legs", "Beine", UnitId::One).range(1.0, 4.0).whole(),\n];'),
    ('            [CaseIssue::OutOfRange { .. }] => "outOfRange",\n', '            [CaseIssue::OutOfRange { .. }] => "outOfRange",\n            [CaseIssue::Fraction { .. }] => "fraction",\n'),
    ("#[test]\nfn a_needed_zero_adds", """#[test]
fn a_fraction_for_a_count_is_refused_in_both_languages() {
    let mut entered = case("T-01", 200.0, 1.0);
    entered.values = entered.values.with_number("legs", 2.9);
    let found = evaluate_case::<Toy>(&entered, AnnexChoice::En);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].explanation.en, "T-01: “Legs” must be a whole number. The case is not calculated.");
    assert_eq!(found[0].explanation.de, "T-01: „Beine“ muss eine ganze Zahl sein. Der Fall wird nicht berechnet.");
    assert_eq!(found[0].remedies.len(), 1);
}

#[test]
fn a_needed_zero_adds"""))

surface = A + "🗂️design-case-surface/🦀️.rs"
edit(surface, ("            range: spec.range.map(|(min, max)| FieldRange::new(min, max)),\n            ..base", '            range: spec.range.map(|(min, max)| FieldRange::new(min, max)),\n            help: spec.whole.then_some(FieldLabel::new("Whole number", "Ganze Zahl")),\n            ..base'))
tests = A + "🗂️design-case-surface/🧪️tests/🔬️unit/🦀️.rs"
text = read(tests)
write(tests, text.rstrip("\n") + """

#[test]
fn a_count_input_says_in_both_languages_that_it_takes_whole_numbers() {
    static COUNT: InputSpec = InputSpec::number("legs", "Legs", "Beine", UnitId::One).whole();
    let help = input_field_spec(&COUNT, 0).help.expect("help");
    assert_eq!((help.en, help.de), ("Whole number", "Ganze Zahl"));
}
""")

commands = A + "✏️edit-rules/🎮️commands/🦀️.rs"
text = read(commands)
start = text.index("/// 🔢️ Carries a numeric write over")
end = text.index("/// 🧪️ Resolves ordered intents")
text = text[:start] + """/// 🔢️ Carries a numeric write over to the leaf's own number kind and a `true` or `false` choice token over to a flag leaf; a count takes whole numbers only, also as typed text such as `3,0`, and refuses a fraction with its field and step; other kinds pass through.
pub fn coerce_like(path: &str, current: &semio_framework_value::DslValue, value: &semio_framework_value::DslValue) -> Result<semio_framework_value::DslValue, String> {
    use semio_framework_value::{DslValue, Number};
    let count = matches!(current, DslValue::Number(Number::UInt(_) | Number::Int(_)));
    let number = match value {
        DslValue::Number(number) => Some(number.as_f64()),
        DslValue::String(token) if count => token.trim().replace(',', ".").parse::<f64>().ok(),
        _ => None,
    };
    Ok(match (current, number, value) {
        (_, Some(number), _) if count && number.fract() != 0.0 => {
            let german = semio_s_plugin_norm_compliance::german_number(number);
            return Err(format!("“{path}” takes whole numbers only, in steps of 1; {number} was entered. / „{path}“ nimmt nur ganze Zahlen in Schritten von 1 an; eingegeben wurde {german}."));
        }
        (DslValue::Number(Number::UInt(_)), Some(number), _) if number >= 0.0 => DslValue::uint(number as u64),
        (DslValue::Number(Number::Int(_)), Some(number), _) => DslValue::int(number as i64),
        (DslValue::Number(Number::Float(_)), Some(number), _) => DslValue::float(number),
        (DslValue::Bool(_), _, DslValue::String(token)) if token == "true" || token == "false" => DslValue::Bool(token == "true"),
        _ => value.clone(),
    })
}

/// 🧮️ The count a numeric remedy asks for: a lower limit rounds up, an upper limit down, an exact value must be whole.
pub fn whole_limit(bound: &RemedyBound, value: f64) -> Option<f64> {
    let nearest = value.round();
    let whole = match bound {
        _ if (value - nearest).abs() <= 1e-9 * nearest.abs().max(1.0) => nearest,
        RemedyBound::AtLeast => value.ceil(),
        RemedyBound::AtMost => value.floor(),
        _ => return None,
    };
    whole.is_finite().then_some(whole)
}

""" + text[end:]
for old, new in (
    ("                if !remedy.required.value.is_finite() || remedy.required.value < 0.0 {\n", "                let count = whole_limit(&remedy.bound, remedy.required.value).filter(|count| *count >= 0.0);\n                let Some(count) = count else {\n"),
    ("                semio_framework_value::DslValue::uint(remedy.required.value.round() as u64)", "                semio_framework_value::DslValue::uint(count as u64)"),
    ("                if !remedy.required.value.is_finite() {\n", "                let Some(count) = whole_limit(&remedy.bound, remedy.required.value) else {\n"),
    ("                semio_framework_value::DslValue::int(remedy.required.value.round() as i64)", "                semio_framework_value::DslValue::int(count as i64)"),
    ('is not a u64 for \'{path}\'", remedy.required.value)));\n                }\n', 'is not a u64 for \'{path}\'", remedy.required.value)));\n                };\n'),
    ('is not an i64 for \'{path}\'", remedy.required.value)));\n                }\n', 'is not an i64 for \'{path}\'", remedy.required.value)));\n                };\n'),
    ("            let value = get_value_at_path(&tree, path).map_or_else(|_| value.clone(), |stored| coerce_like(stored, value));\n", "            let value = match get_value_at_path(&tree, path) {\n                Ok(stored) => coerce_like(path, stored, value)?,\n                Err(_) => value.clone(),\n            };\n"),
):
    assert text.count(old) == 1, (commands, old, text.count(old))
    text = text.replace(old, new)
write(commands, text)

edit(A + "⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs", ("""    assert_eq!(coerce_like(&DslValue::uint(1), &DslValue::float(5.6)), DslValue::uint(6));
    assert_eq!(coerce_like(&DslValue::int(1), &DslValue::float(-2.4)), DslValue::int(-2));
    assert_eq!(coerce_like(&DslValue::String("x".into()), &DslValue::float(1.0)), DslValue::float(1.0));
}
""", """    assert_eq!(coerce_like("n", &DslValue::uint(1), &DslValue::float(6.0)), Ok(DslValue::uint(6)));
    assert_eq!(coerce_like("n", &DslValue::uint(1), &DslValue::String("3,0".into())), Ok(DslValue::uint(3)));
    assert_eq!(coerce_like("n", &DslValue::int(1), &DslValue::String("3.0".into())), Ok(DslValue::int(3)));
    assert_eq!(coerce_like("x", &DslValue::String("x".into()), &DslValue::float(1.0)), Ok(DslValue::float(1.0)));
}

#[test]
fn a_fraction_for_a_count_is_refused_with_its_field_and_step() {
    let refused = coerce_like("studs", &DslValue::uint(1), &DslValue::float(2.9)).unwrap_err();
    assert!(refused.contains("“studs” takes whole numbers only, in steps of 1") && refused.contains("„studs“") && refused.ends_with("2,9."), "{refused}");
    assert!(coerce_like("n", &DslValue::int(1), &DslValue::String("-2,4".into())).is_err());
    assert_eq!(whole_limit(&RemedyBound::AtLeast, 4.2), Some(5.0));
    assert_eq!(whole_limit(&RemedyBound::AtMost, 4.8), Some(4.0));
    assert_eq!(whole_limit(&RemedyBound::Exactly, 4.5), None);
    assert_eq!(whole_limit(&RemedyBound::Exactly, 3.000000000001), Some(3.0));
}
"""))

edit(A + "⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs", ("QuantityKind, Remedy, SubjectRef};", "QuantityKind, Remedy, RemedyBound, SubjectRef};"))

rules = N + "🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs"
edit(rules,
    ("a number written to a flag becomes a flag, a count is rounded,", "a number written to a flag becomes a flag, a count takes whole numbers only,"),
    ("value: &DslValue) -> DslValue {\n    let tree = document.to_value();\n    match (", "value: &DslValue) -> Result<DslValue, String> {\n    let tree = document.to_value();\n    Ok(match ("),
    ("        (Ok(current), _) => coerce_like(current, value),\n        _ => value.clone(),\n    }\n}", "        (Ok(current), _) => return coerce_like(path, current, value),\n        _ => value.clone(),\n    })\n}"),
    ("value: conform(document, path, value) })", "value: conform(document, path, value)? })"))

COUNTS = {
    "en1990": {"category": None, "cc": None, "rc": None, "dsl": None, "il": None, "n": None, "cantilever": None, "crowd": None},
    "en1991": dict.fromkeys(["axles", "class", "runway_beams", "storeys", "terrain", "water_supplies", "wheels", "rail_hslm_b_count"]),
    "en1992": dict.fromkeys(["bars", "bisect", "class", "kappa_points", "m", "n_bars", "n_s", "n_tendons", "nb", "nonlinear_creep_proven", "points", "relax_class", "slab", "special", "steps", "structural_class"]),
    "en1994": dict.fromkeys(["n_r", "fire_enc_bar_count"]),
    "en1995": dict.fromkeys(["sc", "n_layers", "n_members", "n_parts", "n_panels", "n_braced", "n_rods", "n_bolts", "n", "bays", "hole_count", "shear_planes"]),
    "en1996": dict.fromkeys(["class", "frost_class", "group", "rei", "sides", "storeys"]),
    "en1997": {"gk": None, "m": None, "n": "pile columns", "slices": None},
    "en1998": dict.fromkeys(["jacket_bolts_near", "jacket_bolts_far", "frp_splice_count"]),
}
for norm, keys in COUNTS.items():
    found = glob.glob(N + f"🗿️artifacts/*{norm}/**/📚️inputs/🔣️.json", recursive=True)
    assert len(found) == 1, (norm, found)
    source, table = found[0], os.path.join(os.path.dirname(found[0]), "🦀️.rs")
    rows = json.loads(read(source))["inputs"]
    wanted = [r for r in rows if r["key"] in keys and r["kind"] in ("number", "vector", "series") and (keys[r["key"]] is None or keys[r["key"]] in r["en"])]
    missing = set(keys) - {r["key"] for r in wanted}
    assert not missing, (norm, missing)
    text, code = read(source), read(table)
    for row in wanted:
        key, en, scope = row["key"], json.dumps(row["en"], ensure_ascii=False), json.dumps(row["scope"])
        hits = [m for m in re.finditer(r"\{[^{}]*\}", text) if (lambda o: o.get("key") == key and o.get("scope") == row["scope"] and o.get("kind") == row["kind"])(json.loads(m.group(0)))]
        assert len(hits) == 1, (source, key, scope, len(hits))
        kind = re.compile(r'"kind":\s*"\w+",').search(text, hits[0].start(), hits[0].end())
        gap = re.match(r"\s*", text[kind.end():]).group(0)
        text = text[:kind.end()] + gap + '"whole": true,' + text[kind.end():]
        head = r'InputSpec::%s\(%s, %s, "(?:[^"\\]|\\.)*", UnitId::\w+\)' % (row["kind"], re.escape(json.dumps(key)), re.escape(en))
        places = [m for m in re.finditer(head + r"(?P<rest>(?:\.\w+\([^()]*\))*)", code)]
        places = [m for m in places if (f".scope({scope})" in m.group("rest")) == bool(row["scope"]) and ".whole()" not in m.group("rest")]
        assert places, (table, key, scope)
        at = places[0].start("rest")
        code = code[:at] + ".whole()" + code[at:]
    write(source, text)
    write(table, code)
    print(norm, len(wanted), "rows whole")

generator = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️01/NORM-COMPLETE-VISUAL-EUROCODE-PLUGINS/🧰️scripts/catalogue-bridge-gen-inputs.py"
edit(generator,
    ('            if flag == "L":\n                row["lever"] = True\n', '            if flag == "L":\n                row["lever"] = True\n            elif flag == "W":\n                row["whole"] = True\n'),
    ('        if r.get("lever"): s += ".lever()"\n', '        if r.get("lever"): s += ".lever()"\n        if r.get("whole"): s += ".whole()"\n'))
print("\n".join(touched), file=sys.stderr)
