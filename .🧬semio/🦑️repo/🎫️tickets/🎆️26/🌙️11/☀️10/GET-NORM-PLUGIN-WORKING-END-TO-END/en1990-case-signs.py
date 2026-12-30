"""➖️ A negative drift, deflection, acceleration or uplift fails a design case of EN 1990 like a positive one. Usage: A=<✳️any folder> python3 en1990-case-signs.py; writes nothing unless every replacement matches."""
import json, os
from pathlib import Path

A = Path(os.environ["A"])
pending = {}

def sub(path, *changes):
    text = pending.get(path) or path.read_text()
    for old, new, count in changes:
        assert text.count(old) == count, (path.parent.name, text.count(old), old[:90])
        text = text.replace(old, new)
    pending[path] = text

C = A / "🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🦀️.rs"
def magnitude(key, value): return (f'Outcome::limit("{key}", ', f'Outcome::magnitude("{key}", ', 1)
sub(C, *[magnitude(key, None) for key in ("w-net-fin", "w-3", "drift", "storey-drift", "acc-v", "acc-h", "deck-acc", "twist", "deflection", "e-d-vs-x-d", "verification")], (
'''    pub fn minimum(key: &str, en: &str, de: &str, kind''', '''    /// ➖️ A demand limited in magnitude: a movement, an acceleration or an effect against its direction exceeds the limit like one along it.
    pub fn magnitude(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64, steps: String) -> Self {
        Self::limit(key, en, de, kind, value.abs(), capacity, steps)
    }
    pub fn minimum(key: &str, en: &str, de: &str, kind''', 1), (
'''fn within(value: f64, lo''', '''fn non_negative(value: f64, name: &str) -> Result<(), String> {
    if value < 0.0 { Err(format!("input {name} must not be negative")) } else { Ok(()) }
}

/// 🧱️ The product of the factors of a resistance: negative as soon as one factor is, so that two negative entries do not cancel out.
fn capacity_of(factors: &[f64]) -> f64 {
    let size: f64 = factors.iter().map(|factor| factor.abs()).product();
    if factors.iter().any(|factor| *factor < 0.0) { -size } else { size }
}

fn within(value: f64, lo''', 1), (
'''    let xd = eta * xk / gamma_m;''', '''    let xd = capacity_of(&[eta, xk]) / gamma_m;''', 1), (
'''    let x_d = eta * x_k / gamma_m;
    let r_d = section * x_d / gamma_rd;''', '''    let x_d = capacity_of(&[eta, x_k]) / gamma_m;
    let r_d = capacity_of(&[section, x_d]) / gamma_rd;''', 1), (
'''    let spectrum = parse_pairs(c.s("spectrum")?)?;
''', '''    let spectrum = parse_pairs(c.s("spectrum")?)?;
    non_negative(spectrum.iter().map(|(range, cycles)| range.min(*cycles)).fold(0.0, f64::min), "spectrum")?;
''', 1), (
'''fn envelope(ctx''', '''/// ➖️ The effect against the main direction (uplift) next to the same resistance; none without a resistance or without a reversal.
fn reversed(ctx: &Context, actions: &[Action], equation: Equation, (key, en, de): (&str, &str, &str), r_d: Option<f64>) -> Result<Option<Outcome>, String> {
    let Some(r_d) = r_d else { return Ok(None) };
    let combos = combinations_dir(ctx, actions, equation, -1.0)?;
    Ok(governing_min(&combos)
        .filter(|combination| combination.total() < 0.0)
        .map(|combination| Outcome::magnitude(&format!("{key}-min"), &format!("{en} – effect reversal (minimum)"), &format!("{de} – Vorzeichenwechsel (Minimum)"), DIM, combination.total(), r_d, combination.describe())))
}

fn envelope(ctx''', 1), (
'''    out.push(limit_or_info("e610", "Eq. 6.10 governing", "Gl. 6.10 maßgebend", worst.total(), r_d, worst.describe()));
''', '''    out.push(limit_or_info("e610", "Eq. 6.10 governing", "Gl. 6.10 maßgebend", worst.total(), r_d, worst.describe()));
    out.extend(reversed(&ctx, &actions, Equation::E610, ("e610", "Eq. 6.10 governing", "Gl. 6.10 maßgebend"), r_d)?);
''', 1), (
'''        out.push(limit_or_info("e610ab",''', '''        out.extend(reversed(&ctx, &actions, Equation::E610a, ("e610a", "Eq. 6.10a governing", "Gl. 6.10a maßgebend"), r_d)?);
        out.extend(reversed(&ctx, &actions, Equation::E610b, ("e610b", "Eq. 6.10b governing", "Gl. 6.10b maßgebend"), r_d)?);
        out.push(limit_or_info("e610ab",''', 1), (
'''    Ok(vec![limit_or_info("6.11b", "Eq. 6.11b governing", "Gl. 6.11b maßgebend", worst.total(), resistance(c), worst.describe()), info(''', '''    let mut out = vec![limit_or_info("6.11b", "Eq. 6.11b governing", "Gl. 6.11b maßgebend", worst.total(), resistance(c), worst.describe()), info(''', 1), (
'''.steps_de("eine je A_d und Leiteinwirkung")])
''', '''.steps_de("eine je A_d und Leiteinwirkung")];
    out.extend(reversed(&ctx, &actions, Equation::E611b, ("6.11b", "Eq. 6.11b governing", "Gl. 6.11b maßgebend"), resistance(c))?);
    Ok(out)
''', 1), (
'''    Ok(vec![limit_or_info("6.12b", "Eq. 6.12b governing", "Gl. 6.12b maßgebend", worst.total(), resistance(c), worst.describe())])
''', '''    let mut out = vec![limit_or_info("6.12b", "Eq. 6.12b governing", "Gl. 6.12b maßgebend", worst.total(), resistance(c), worst.describe())];
    out.extend(reversed(&ctx, &actions, Equation::E612b, ("6.12b", "Eq. 6.12b governing", "Gl. 6.12b maßgebend"), resistance(c))?);
    Ok(out)
''', 1), (
'''        out.push(limit_or_info(key, en, de, worst.total(), c.opt(limit_key), worst.describe()));
''', '''        out.push(limit_or_info(key, en, de, worst.total(), c.opt(limit_key), worst.describe()));
        out.extend(reversed(&ctx, &actions, equation, (key, en, de), c.opt(limit_key))?);
''', 1), (
'''        out.push(limit_or_info(&format!("{key}-e610"), &format!("{title} Eq. 6.10 governing"), &format!("{title} Gl. 6.10 maßgebend"), worst.total(), r_d, worst.describe()));
''', '''        let (key, en, de) = (format!("{key}-e610"), format!("{title} Eq. 6.10 governing"), format!("{title} Gl. 6.10 maßgebend"));
        out.push(limit_or_info(&key, &en, &de, worst.total(), r_d, worst.describe()));
        out.extend(reversed(&ctx, &actions, Equation::E610, (key.as_str(), en.as_str(), de.as_str()), r_d)?);
''', 1), (
"""f(f1), f(f_min))));""", """f(f1), f(f_min))).positive_bound(c, "f_min"));""", 1), (
""".rests_on(c, &["deflection"]));""", """.rests_on(c, &["deflection"]).positive_bound(c, "deflection_ratio"));""", 1), (
""".rests_on(c, &["e_mean", "e2_mean"]),""", """.rests_on(c, &["e_mean", "e2_mean"]).positive_bound(c, "beta_t"),""", 1), (
""".rests_on(c, &["e_mean"]),""", """.rests_on(c, &["e_mean"]).positive_bound(c, "beta_t"),""", 1), (
'''    pub fn limit(key: &str, en: &str, de: &str, kind''', '''    /// 🚧️ Names an entered bound that is not positive: a comparison it lets pass stays open, a failing one stays a failure.
    fn positive_bound(mut self, case: &Case, key: &'static str) -> Self {
        if case.opt(key).is_some_and(|value| value <= 0.0) {
            self.open.push(key);
        }
        self
    }
    pub fn limit(key: &str, en: &str, de: &str, kind''', 1), (
"the input is missing or 0 for {listed}.", "the input is missing or not positive for {listed}.", 1), (
"Die Eingabe fehlt oder ist 0 für {listed}.", "Die Eingabe fehlt oder ist nicht positiv für {listed}.", 1), (
'''    let (eta_d, gamma_m) = (c.o("eta_d", 1.0), c.o("gamma_m", 1.0));
''', '''    let (eta_d, gamma_m) = (c.o("eta_d", 1.0), c.o("gamma_m", 1.0));
    non_negative(c.o("v_rt", 0.0), "v_rt")?;
''', 1), (
'''    let v = c.n("v")?;
    let kn''', '''    let v = c.n("v")?;
    non_negative(v, "v")?;
    let kn''', 1))

O = A / "🔮️oracles/⚖️compliance/🐍️.py"
sub(O, (
'''def minimum(provided, required):''', '''def magnitude(d, c):
    """➖️ EN 1990 A1.4.1 and A2.4 limit the size of a movement; its direction does not matter."""
    return limit(abs(d), c)


def capacity(*factors):
    """🧱️ A resistance with a negative factor is no resistance, even if a second negative factor turns the product positive."""
    size = abs(math.prod(factors))
    return -size if min(factors) < 0 else size


def uplift(out, key, cs, r):
    """🔃️ The same resistance has to carry the most negative combination (6.4.1: E_d is the effect, in both directions)."""
    low = min(map(total, cs), default=0.0)
    if r is not None and low < 0:
        out[f"{key}-min"] = limit(-low, r)


def minimum(provided, required):''', 1),
('xd = num.get("eta", 1.0) * num["x_k"] / gm', 'xd = capacity(num.get("eta", 1.0), num["x_k"]) / gm', 1),
('limit(num["e_d"], xd)', 'magnitude(num["e_d"], xd)', 1),
('xd = num.get("eta", 1.0) * num["x_k"] / num["gamma_m"]; rd = num.get("section", 1.0) * xd / num.get("gamma_rd", 1.0)', 'xd = capacity(num.get("eta", 1.0), num["x_k"]) / num["gamma_m"]; rd = capacity(num.get("section", 1.0), xd) / num.get("gamma_rd", 1.0)', 1),
('out["verification"] = limit(', 'out["verification"] = magnitude(', 1), ('out["w-net-fin"] = limit(', 'out["w-net-fin"] = magnitude(', 1), ('out["w-3"] = limit(', 'out["w-3"] = magnitude(', 1),
('limit(num["u"],', 'magnitude(num["u"],', 1), ('limit(num["u_storey"],', 'magnitude(num["u_storey"],', 1), ('limit(num["acc_v"],', 'magnitude(num["acc_v"],', 1), ('limit(num["acc_h"],', 'magnitude(num["acc_h"],', 1),
('limit(num["deck_acc"],', 'magnitude(num["deck_acc"],', 1), ('limit(num["twist"],', 'magnitude(num["twist"],', 1), ('limit(num["deflection"],', 'magnitude(num["deflection"],', 1), (
'''out["e610"] = lim_or_info(total(w), r)
''', '''out["e610"] = lim_or_info(total(w), r)
        uplift(out, "e610", combos(actions, "6.10", annex, group, fam, kfi, d=-1.0), r)
''', 1), (
'''out["e610ab"] = lim_or_info(max(a, b), r)
''', '''out["e610ab"] = lim_or_info(max(a, b), r)
            for eq in ("6.10a", "6.10b"):
                uplift(out, eq.replace("6.", "e6"), combos(actions, eq, annex, group, fam, kfi, d=-1.0), r)
''', 1), (
'''out["branches"] = info(len(cs))
''', '''out["branches"] = info(len(cs))
        uplift(out, "6.11b", combos(actions, "6.11b", annex, group, "str", kfi, text.get("lead_psi", "psi1") != "psi2", d=-1.0), num.get("r_d"))
''', 1), (
'''"6.12b", annex, group, "str", kfi))), num.get("r_d"))
''', '''"6.12b", annex, group, "str", kfi))), num.get("r_d"))
        uplift(out, "6.12b", combos(actions, "6.12b", annex, group, "str", kfi, d=-1.0), num.get("r_d"))
''', 1), (
'''            out[key] = lim_or_info(total(worst(combos(actions, eq, annex, group, "str", kfi))), num.get(lim))
''', '''            out[key] = lim_or_info(total(worst(combos(actions, eq, annex, group, "str", kfi))), num.get(lim))
            uplift(out, key, combos(actions, eq, annex, group, "str", kfi, d=-1.0), num.get(lim))
''', 1), (
'''            out[key] = lim_or_info(total(worst(combos(actions, "6.10", annex, 2, fam, kfi))), r)
''', '''            out[key] = lim_or_info(total(worst(combos(actions, "6.10", annex, 2, fam, kfi))), r)
            uplift(out, key, combos(actions, "6.10", annex, 2, fam, kfi, d=-1.0), r)
''', 1))

fixture = A / "🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json"
source = fixture.read_text(); cases = json.loads(source)
start = len(cases)
UPLIFT = "G1|G|50;S|Q|10|snow;W|Q|-200|wind"
new = [
    ("E90.10", "xd-reversed", "De", {"x_k": 355, "eta": 0.9, "e_d": -400}, {"material": "steel"}),
    ("E90.16", "uplift-de", "De", {"r_d": 150, "altitude": 200}, {"actions": UPLIFT}),
    ("E90.16", "uplift-en", "En", {"r_d": 150, "altitude": 200}, {"actions": UPLIFT}),
    ("E90.17", "uplift-accidental", "De", {"r_d": 60, "altitude": 200}, {"actions": UPLIFT + ";A1|A|-120"}),
    ("E90.18", "uplift-seismic", "De", {"r_d": 60, "altitude": 200}, {"actions": UPLIFT + ";E1|E|150"}),
    ("E90.19", "uplift-sls", "De", {"cd_char": 100, "cd_freq": 100, "cd_qp": 100, "altitude": 200}, {"actions": UPLIFT}),
    ("E90.20", "partial-reversed", "De", {"gamma_f": 1.35, "gamma_sd": 1.05, "gamma_m": 1.1, "gamma_rd": 1.05, "f_rep": -300, "x_k": 355, "eta": 1.0, "section": 1.0}, {}),
    ("E90.24", "sls-upward", "De", {"span": 6, "w1": -10, "w2": -5, "w3": -25, "u": -20, "height": 5, "u_storey": -15, "h_storey": 3}, {}),
    ("E90.26", "bridge-uplift", "De", {"r_d": 150}, {"actions": "G1|G|50;TS|Q|20|road_traffic|gr1a;W|Q|-200|wind_bridge"}),
    ("E90.27", "bridge-upward", "De", {"acc_v": -0.9, "acc_h": -0.3, "deck_acc": -4, "twist": -5, "v_kmh": 160, "deflection": -40, "span": 15}, {"track": "ballasted"}),
]
ids = {case["id"] for case in cases}
assert not ids & {row[1] for row in new}
tail = [{"entry": entry, "id": name, "annex": annex, "num": num, "text": text} for entry, name, annex, num, text in new]
if os.environ.get("CATEGORIES"): print({part.split("|")[3] for case in cases for part in case["text"].get("actions", "").split(";") if part.count("|") > 2})
body = source.rstrip()
assert body.endswith("]")
import re
indent = re.search(r"\n(\s*)\{", source)
inline = json.dumps(cases, ensure_ascii=False, indent=2) == body
pending[fixture] = (json.dumps(cases + tail, ensure_ascii=False, indent=2) if inline else body[:-1].rstrip() + "".join(",\n" + (indent.group(1) if indent else "  ") + json.dumps(row, ensure_ascii=False) for row in tail) + "\n]") + source[len(body):]
assert json.loads(pending[fixture]) == cases + tail
G = A / "🧪️tests/📇️catalogue-en1990-1/🥒️.feature"
pending[G] = G.read_text().rstrip("\n") + "\n" + "".join(f"      | {row[0].lower().replace('.', '-')}-{start + n} | {start + n}    | {row[0]} | {row[1]} |\n" for n, row in enumerate(new))

R = A / "🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs"
sub(R, ("use semio_s_artifact_norm_en1990_checks::*;\n", "use semio_s_artifact_norm_en1990_checks::*;\nuse semio_s_artifact_norm_en1990_checks::catalogue::{evaluate_case, evaluate_outcomes, Case};\n", 1), ('''#[test]
fn a_catalogue_case_names_the_input_it_lacks() {''', '''/// ➖️ The size of a movement or an effect decides, not its direction: a negative entry has the verdict and the utilisation of the positive one.
#[test]
fn a_negative_entry_fails_a_design_case_like_a_positive_one() {
    let rows = |id: &str, case: &Case| evaluate_case(id, case).into_iter().filter(|check| check.limit.value > 0.0 && check.utilization > 0.0).map(|check| (check.id, check.status, check.utilization)).collect::<Vec<_>>();
    for (id, fixed, signed) in [
        ("E90.10", &[("x_k", 355.0), ("gamma_m", 1.0)][..], &[("e_d", 400.0)][..]),
        ("E90.20", &[("gamma_f", 1.35), ("gamma_m", 1.1), ("x_k", 355.0)][..], &[("f_rep", 300.0)][..]),
        ("E90.24", &[("span", 6.0), ("height", 5.0), ("h_storey", 3.0)][..], &[("w1", 10.0), ("w2", 5.0), ("w3", 25.0), ("u", 20.0), ("u_storey", 15.0)][..]),
        ("E90.27", &[("v_kmh", 160.0), ("span", 15.0)][..], &[("acc_v", 0.9), ("acc_h", 0.3), ("deck_acc", 4.0), ("twist", 5.0), ("deflection", 40.0)][..]),
    ] {
        let case = |sign: f64| signed.iter().fold(fixed.iter().fold(Case::new("c", AnnexChoice::De), |case, (key, value)| case.with_n(key, *value)), |case, (key, value)| case.with_n(key, sign * value));
        let (up, down) = (rows(id, &case(1.0)), rows(id, &case(-1.0)));
        assert_eq!(up, down, "{id}");
        assert_eq!(down.iter().filter(|row| row.1 == CheckStatus::Fail).count(), if id == "E90.24" { 4 } else { signed.len() }, "{id}: {down:?}");
    }
}

/// 🔃️ An uplift is compared with the same resistance as the effect along the main direction.
#[test]
fn an_uplift_beyond_the_resistance_fails_the_combination_cases() {
    let status = |id: &str, extra: &str, key: &str, r_d: f64| {
        let case = Case::new("c", AnnexChoice::De).with_s("actions", &format!("G1|G|50;W|Q|-200|wind{extra}")).with_n(key, r_d);
        evaluate_case(id, &case).into_iter().filter(|check| check.id.contains("-min.")).map(|check| check.status).collect::<Vec<_>>()
    };
    for (id, extra, key) in [("E90.16", "", "r_d"), ("E90.17", ";A1|A|-120", "r_d"), ("E90.18", ";E1|E|150", "r_d"), ("E90.19", "", "cd_char")] {
        assert_eq!(status(id, extra, key, 20.0), [CheckStatus::Fail], "{id}");
        assert!(status(id, extra, key, 1000.0).iter().all(|status| *status != CheckStatus::Fail), "{id}");
    }
}

/// 🚫️ A negative stress range, cycle number or coefficient of variation is refused: it would lower the damage or raise the design value. A bound that is not positive leaves its own row open and hides no failure.
#[test]
fn negative_scatter_and_spectrum_entries_are_refused() {
    let refused = |id: &str, case: Case| evaluate_outcomes(id, &case).err().unwrap_or_else(|| panic!("{id} accepts a negative entry"));
    let fatigue = |spectrum: &str| Case::new("c", AnnexChoice::De).with_n("delta_sigma_c", 80.0).with_s("spectrum", spectrum);
    assert!(refused("E90.21", fatigue("-100:1000000")).contains("spectrum"));
    assert!(refused("E90.21", fatigue("100:2000000;100:-2000000")).contains("spectrum"));
    assert!(refused("E90.30", Case::new("c", AnnexChoice::De).with_n("n", 5.0).with_n("mean", 50.0).with_n("v", -0.1)).contains("input v "));
    let deflected = Case::new("c", AnnexChoice::De).with_n("span", 6.0).with_n("w1", 40.0).with_n("w3", 1.0).with_n("f1", 5.0).with_n("f_min", 0.0);
    let status = |key: &str| evaluate_case("E90.24", &deflected).into_iter().find(|check| check.id == format!("en1990.e90.24.{key}.c")).expect("row").status;
    assert_eq!((status("w-net-fin"), status("vibration")), (CheckStatus::Fail, CheckStatus::UnverifiedBasis));
}

#[test]
fn a_catalogue_case_names_the_input_it_lacks() {''', 1))

for path, text in pending.items():
    path.write_text(text)
print(len(pending), "files written")
