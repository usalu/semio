//! 🔥️ Fire design of EN 1992-1-2 as catalogue entries R-01 … R-08: tabulated data, ISO 834 temperature field by finite differences, 500 °C isotherm and zone method. See [`super`].

use super::*;

/// 📚 One tabulated row: R class in minutes, minimum dimension and axis distance in mm.
pub type FireRow = (f64, f64, f64);

const BEAM_SS: [[FireRow; 6]; 4] = [
    [(30.0, 80.0, 25.0), (60.0, 120.0, 40.0), (90.0, 150.0, 55.0), (120.0, 200.0, 65.0), (180.0, 240.0, 80.0), (240.0, 280.0, 90.0)],
    [(30.0, 120.0, 20.0), (60.0, 160.0, 35.0), (90.0, 200.0, 45.0), (120.0, 240.0, 60.0), (180.0, 300.0, 70.0), (240.0, 350.0, 80.0)],
    [(30.0, 160.0, 15.0), (60.0, 200.0, 30.0), (90.0, 300.0, 40.0), (120.0, 300.0, 55.0), (180.0, 400.0, 65.0), (240.0, 500.0, 75.0)],
    [(30.0, 200.0, 15.0), (60.0, 300.0, 25.0), (90.0, 400.0, 35.0), (120.0, 500.0, 50.0), (180.0, 600.0, 60.0), (240.0, 700.0, 70.0)],
];
const BEAM_CONT: [[FireRow; 6]; 2] = [
    [(30.0, 80.0, 15.0), (60.0, 120.0, 25.0), (90.0, 150.0, 35.0), (120.0, 200.0, 45.0), (180.0, 240.0, 60.0), (240.0, 280.0, 75.0)],
    [(30.0, 160.0, 12.0), (60.0, 200.0, 12.0), (90.0, 250.0, 25.0), (120.0, 300.0, 35.0), (180.0, 400.0, 50.0), (240.0, 500.0, 60.0)],
];
const SLAB_ONE_WAY: [FireRow; 6] = [(30.0, 60.0, 10.0), (60.0, 80.0, 20.0), (90.0, 100.0, 30.0), (120.0, 120.0, 40.0), (180.0, 150.0, 55.0), (240.0, 175.0, 65.0)];
const SLAB_TWO_WAY: [FireRow; 6] = [(30.0, 60.0, 10.0), (60.0, 80.0, 10.0), (90.0, 100.0, 15.0), (120.0, 120.0, 20.0), (180.0, 150.0, 30.0), (240.0, 175.0, 40.0)];
const SLAB_FLAT: [FireRow; 6] = [(30.0, 150.0, 10.0), (60.0, 180.0, 15.0), (90.0, 200.0, 25.0), (120.0, 200.0, 35.0), (180.0, 200.0, 45.0), (240.0, 200.0, 50.0)];
const COLUMN_A: [[FireRow; 6]; 3] = [
    [(30.0, 200.0, 25.0), (60.0, 200.0, 25.0), (90.0, 200.0, 31.0), (120.0, 250.0, 40.0), (180.0, 350.0, 45.0), (240.0, 350.0, 61.0)],
    [(30.0, 200.0, 25.0), (60.0, 200.0, 36.0), (90.0, 300.0, 45.0), (120.0, 350.0, 45.0), (180.0, 350.0, 63.0), (240.0, 450.0, 75.0)],
    [(30.0, 200.0, 32.0), (60.0, 250.0, 46.0), (90.0, 350.0, 53.0), (120.0, 350.0, 57.0), (180.0, 450.0, 70.0), (240.0, 450.0, 80.0)],
];
const WALL: [FireRow; 6] = [(30.0, 120.0, 10.0), (60.0, 130.0, 10.0), (90.0, 140.0, 25.0), (120.0, 160.0, 35.0), (180.0, 210.0, 50.0), (240.0, 270.0, 60.0)];
const TENSION: [FireRow; 6] = [(30.0, 80.0, 25.0), (60.0, 120.0, 40.0), (90.0, 150.0, 55.0), (120.0, 200.0, 65.0), (180.0, 240.0, 80.0), (240.0, 280.0, 90.0)];

/// 📈 Interpolate (dimension, axis distance) of a row set at the fire resistance `r` in minutes.
pub fn interp_rows(rows: &[FireRow], r: f64) -> (f64, f64) {
    let dims: Vec<(f64, f64)> = rows.iter().map(|x| (x.0, x.1)).collect();
    let axes: Vec<(f64, f64)> = rows.iter().map(|x| (x.0, x.2)).collect();
    (interp(&dims, r), interp(&axes, r))
}

pub fn pick(kind: &str, sub: &str, width_or_mu: f64) -> Result<Vec<FireRow>, Refusal> {
    Ok(match kind {
        "beam" | "beam_ss" => {
            let mut best: Option<Vec<FireRow>> = None;
            for col in BEAM_SS.iter() {
                let ok = col.iter().all(|r| r.1 <= width_or_mu || r.0 > 240.0) || width_or_mu >= col[0].1;
                if ok { best = Some(col.to_vec()); }
            }
            best.unwrap_or_else(|| BEAM_SS[0].to_vec())
        }
        "beam_cont" => BEAM_CONT[0].to_vec(),
        "slab" => if sub == "two_way" { SLAB_TWO_WAY.to_vec() } else { SLAB_ONE_WAY.to_vec() },
        "flat_slab" => SLAB_FLAT.to_vec(),
        "column" => {
            let m = width_or_mu;
            let j = if m <= 0.2 { 0 } else if m <= 0.5 { 1 } else { 2 };
            COLUMN_A[j].to_vec()
        }
        "wall" => WALL.to_vec(),
        "tension" => TENSION.to_vec(),
        _ => return Err(Refusal::not_offered("kind", kind)),
    })
}

/// 📏 Beam width (mm) from which a_sd = a holds without the 10 mm of the corner bars, at `r` minutes (Tables 5.5 and 5.6).
pub fn ample_beam_width(continuous: bool, r: f64) -> f64 {
    interp_rows(if continuous { &BEAM_CONT[1] } else { &BEAM_SS[2] }, r).0
}

/// 📏 Smallest axis distance (mm) of Table 5.5 over the columns whose minimum width does not exceed `width_mm`, at `r` minutes.
pub fn beam_axis_for_width(width_mm: f64, r: f64) -> f64 {
    let best = BEAM_SS.iter().map(|col| interp_rows(col, r)).filter(|(d, _)| *d <= width_mm).map(|(_, a)| a).fold(f64::MAX, f64::min);
    if best == f64::MAX { interp_rows(&BEAM_SS[0], r).1 } else { best }
}

/// 🏅 Largest standard resistance R (min) reached by dimension and axis distance for the member kind.
pub fn r_achieved(kind: &str, sub: &str, key: f64, dim: f64, a: f64) -> Result<f64, Refusal> {
    if kind == "beam" || kind == "beam_ss" {
        let mut best = 0.0f64;
        for col in BEAM_SS.iter() {
            for r in col.iter() { if dim >= r.1 && a >= r.2 { best = best.max(r.0); } }
        }
        return Ok(best);
    }
    let rows = pick(kind, sub, key)?;
    Ok(rows.iter().filter(|r| dim >= r.1 && a >= r.2).map(|r| r.0).fold(0.0, f64::max))
}

/// 📏️ Longest effective length l_0,fi (mm) and highest load level μ_fi for which Table 5.2a holds. Written from memory, not compared with the printed standard.
const COLUMN_TABLE_REACH: (f64, f64) = (3000.0, 0.7);

const TABLE_FAILS: (&str, &str) = (" [The column lies beyond the range of the table and does not even reach its value at the end of the range.]", " [Die Stütze liegt außerhalb des Bereichs der Tabelle und erreicht nicht einmal deren Wert am Ende des Bereichs.]");
const COLUMN_SEPARATELY: (&str, &str) = ("Verify the column in fire by calculation, for example with a design case R-05.", "Die Stütze im Brandfall rechnerisch nachweisen, zum Beispiel mit einem Bemessungsfall R-05.");

/// 🔒️ A column longer in fire than Table 5.2a covers.
const LONG_COLUMN: Bound = Bound {
    code: "rule.column-table-length",
    key: "l0_fi",
    open: ("The effective length in fire is larger than the 3 m of the column table; the table does not verify this column.", "Die Knicklänge im Brandfall ist größer als die 3 m der Stützentabelle; die Tabelle weist diese Stütze nicht nach."),
    proven: TABLE_FAILS,
    action: COLUMN_SEPARATELY,
};

/// 🔒️ A column with a higher load level in fire than Table 5.2a covers.
const HEAVY_COLUMN: Bound = Bound {
    code: "rule.column-table-load-level",
    key: "mu_fi",
    open: ("The load level in fire is higher than the 0.7 of the column table; the table does not verify this column.", "Der Ausnutzungsgrad im Brandfall ist höher als die 0,7 der Stützentabelle; die Tabelle weist diese Stütze nicht nach."),
    proven: TABLE_FAILS,
    action: COLUMN_SEPARATELY,
};

/// 🔒️ A wall whose heated sides are not entered: the table holds for fire on one side.
const WALL_ONE_SIDE: Bound = Bound {
    code: "rule.wall-heated-sides",
    key: "kind",
    open: ("The wall table is read for fire on one side; a wall heated on both sides needs larger values, which the program does not have.", "Die Wandtabelle gilt hier für Brand auf einer Seite; eine beidseitig beflammte Wand braucht größere Werte, die das Programm nicht enthält."),
    proven: TABLE_FAILS_WALL,
    action: ("Confirm that only one side is heated, or verify the wall for fire on both sides.", "Bestätigen, dass nur eine Seite beflammt ist, oder die Wand für Brand auf beiden Seiten nachweisen."),
};

const TABLE_FAILS_WALL: (&str, &str) = (" [The wall fails already with fire on one side.]", " [Die Wand genügt schon bei Brand auf einer Seite nicht.]");

/// 🔒️ A two-way slab whose side ratio is not entered: the axis distance holds up to l_y/l_x = 1.5.
const TWO_WAY_RATIO: Bound = Bound {
    code: "rule.two-way-side-ratio",
    key: "sub",
    open: ("The axis distance holds for a two-way slab supported at all four edges with l_y/l_x of at most 1.5; a longer slab needs a larger one.", "Der Achsabstand gilt für eine zweiachsig gespannte, vierseitig gelagerte Platte mit l_y/l_x bis 1,5; eine längere Platte braucht einen größeren."),
    proven: (" [The slab fails already with the values for l_y/l_x of at most 1.5.]", " [Die Platte genügt schon mit den Werten für l_y/l_x bis 1,5 nicht.]"),
    action: ("Confirm the side ratio, or verify the slab as a one-way slab.", "Das Seitenverhältnis bestätigen oder die Platte als einachsig gespannt nachweisen."),
};

/// 🔒️ Concrete above C50/60, for which the tables do not hold without the additions of 6.4.3.
const HIGH_STRENGTH: Bound = Bound {
    code: "rule.fire-high-strength",
    key: "fck",
    open: ("The fire tables hold for normal strength concrete; above C50/60 larger dimensions and axis distances are needed (6.4.3), for which the program has no confirmed rule.", "Die Brandschutztabellen gelten für normalfesten Beton; über C50/60 sind größere Abmessungen und Achsabstände nötig (6.4.3), für die das Programm keine bestätigte Regel hat."),
    proven: (" [The member fails already with the values for normal strength concrete.]", " [Das Bauteil genügt schon mit den Werten für normalfesten Beton nicht.]"),
    action: ("Verify the high strength concrete in fire separately.", "Den hochfesten Beton im Brandfall gesondert nachweisen."),
};

/// 🎚️ The load level μ_fi of a column case and the bound of the column table it lies beyond: a missing μ_fi or l_0,fi is noted, so that a satisfied row stays open. See EN 1992-1-2 5.3.2.
fn column_table(c: &Case) -> (f64, Option<Bound>) {
    let (longest, highest) = COLUMN_TABLE_REACH;
    let (level, length) = (c.o("mu_fi", highest), c.noted("l0_fi"));
    let long = length.is_some_and(|length| length > longest).then_some(LONG_COLUMN);
    (level, long.or((level > highest).then_some(HEAVY_COLUMN)))
}

/// 🔥️ Tabulated fire resistance (EN 1992-1-2 5.3 to 5.7) by member kind.
pub fn r01(c: &Case) -> R {
    let kind = c.s("kind")?;
    let r = c.pos("r_class")?;
    let sub = c.so("sub", "one_way");
    let (key, bound) = if kind == "column" { column_table(c) } else { (0.0, None) };
    let bound = bound.or((c.o("fck", 30.0) > 50.0).then_some(HIGH_STRENGTH)).or((kind == "wall").then_some(WALL_ONE_SIDE)).or((kind == "slab" && sub == "two_way").then_some(TWO_WAY_RATIO));
    let dim = c.pos("dim")?;
    let a = c.pos("a")?;
    let (mut dmin, mut amin) = if kind == "beam" || kind == "beam_ss" {
        let mut best = (f64::MAX, f64::MAX);
        for col in BEAM_SS.iter() {
            let (d, ax) = interp_rows(col, r);
            if dim >= d && ax < best.1 { best = (d, ax); }
        }
        if best.1 == f64::MAX { let (d, ax) = interp_rows(&BEAM_SS[3], r); best = (d, ax); }
        best
    } else {
        interp_rows(&pick(kind, sub, key)?, r)
    };
    if c.o("fck", 30.0) >= 70.0 { amin += c.ndp("ndp.en1992.spalling-add-mm"); dmin = dmin.max(0.0); }
    let achieved = r_achieved(kind, sub, key, dim, a)?;
    Ok(vec![
        Outcome::length_min("dim", "Minimum dimension", "Mindestabmessung", dim, dmin, Steps::new(format!("b_min or h_s = {} mm", f(dmin)), format!("b_min oder h_s = {} mm", f_de(dmin)))).bounded(bound),
        Outcome::length_min("axis", "Axis distance", "Achsabstand", a, amin, bilingual(|f, _| format!("a_min = {} mm", f(amin)))).bounded(bound),
        Outcome::num("r_achieved", "Achieved fire resistance R (min)", "Erreichte Feuerwiderstandsdauer R (min)", achieved, Steps::new("largest tabulated class satisfied", "größte tabellierte Klasse erfüllt")).bounded(bound),
    ])
}

/// 🌡 ISO 834 gas temperature in °C at t minutes.
pub fn iso834(t_min: f64) -> f64 {
    20.0 + 345.0 * (8.0 * t_min + 1.0).log10()
}

/// 🔥 Exposed faces `(left, right, bottom, top)` of a case spelled with the letters `l`, `r`, `b`, `t`.
fn faces_of(spec: &str) -> fire_field::Faces {
    (spec.contains('l'), spec.contains('r'), spec.contains('b'), spec.contains('t'))
}

/// 🔥️ Sides (mm) and duration (min) of the section of R-02 and R-03, within the range of our fire field.
fn fire_inputs(c: &Case) -> Result<(f64, f64, f64), Refusal> {
    let side = |key: &str| within(key, c.pos(key)?, model_range::FIRE_SIDE);
    Ok((side("b")?, side("h")?, within("t_min", c.pos("t_min")?, model_range::FIRE_MINUTES)?))
}

pub fn r02(c: &Case) -> R {
    let (b, h, t) = fire_inputs(c)?;
    let field = fire_field::solve(b / 1000.0, h / 1000.0, faces_of(c.so("faces", "blr")), t, c.o("moisture", 1.5)).ok_or_else(|| Refusal::inconsistent(&["b", "h"]))?;
    let at = |y: f64, z: f64| field.at((y - b / 2.0) / 1000.0, (z - h / 2.0) / 1000.0);
    let mut v = vec![Outcome::num("gas", "Gas temperature θ_g (°C)", "Gastemperatur θ_g (°C)", iso834(t), "20 + 345 log10(8t + 1)".into())];
    let (py, pz) = (c.l("point_y").map(|v| v.to_vec()).unwrap_or_default(), c.l("point_z").map(|v| v.to_vec()).unwrap_or_default());
    for (i, (y, z)) in py.iter().zip(pz.iter()).enumerate() {
        v.push(Outcome::num(&format!("theta_{i}"), &format!("Temperature at point {i} (°C)"), &format!("Temperatur an Punkt {i} (°C)"), at(*y, *z), bilingual(|f, _| format!("y = {}, z = {}", f(*y), f(*z)))));
    }
    v.push(Outcome::mm("a500_bottom", "500 °C isotherm depth from the bottom face", "Tiefe der 500-°C-Isotherme von der Unterseite", field.bottom_depth(500.0) * 1000.0, Steps::new("mid-width section", "Querschnitt in Breitenmitte")));
    v.push(Outcome::num("theta_max", "Maximum section temperature (°C)", "Höchste Querschnittstemperatur (°C)", field.peak(), "".into()));
    Ok(v)
}

/// 🧱 k_c(θ) of siliceous concrete (Table 3.1).
pub fn kc_theta(theta: f64) -> f64 {
    interp(&[(20.0, 1.0), (100.0, 1.0), (200.0, 0.95), (300.0, 0.85), (400.0, 0.75), (500.0, 0.60), (600.0, 0.45), (700.0, 0.30), (800.0, 0.15), (900.0, 0.08), (1000.0, 0.04), (1100.0, 0.01), (1200.0, 0.0)], theta)
}

/// 🔩 k_s(θ) of hot-rolled reinforcing steel (Table 3.2a).
pub fn ks_theta(theta: f64) -> f64 {
    interp(&[(20.0, 1.0), (400.0, 1.0), (500.0, 0.78), (600.0, 0.47), (700.0, 0.23), (800.0, 0.11), (900.0, 0.06), (1000.0, 0.04), (1100.0, 0.02), (1200.0, 0.0)], theta)
}

pub fn r07(c: &Case) -> R {
    let th = c.n("theta")?;
    Ok(vec![Outcome::num("kc", "k_c(θ)", "k_c(θ)", kc_theta(th), Steps::new("Table 3.1", "Tabelle 3.1")), Outcome::num("ks", "k_s(θ)", "k_s(θ)", ks_theta(th), Steps::new("Table 3.2a", "Tabelle 3.2a")), Outcome::num("eps_th", "Thermal strain of concrete (permille)", "Thermische Dehnung Beton (Promille)", (if th <= 700.0 { -1.8e-4 + 9e-6 * th + 2.3e-11 * th.powi(3) } else { 14.0e-3 }) * 1000.0, "3.3.1".into())])
}

pub fn r03(c: &Case) -> R {
    let (b, h, t) = fire_inputs(c)?;
    let (fck, fyk, as_) = (c.pos("fck")?, c.o("fyk", 500.0), c.pos("as")?);
    let (ybar, zbar) = (c.o("bar_y", b / 2.0) - b / 2.0, c.pos("a")? - h / 2.0);
    let field = fire_field::solve(b / 1000.0, h / 1000.0, faces_of(c.so("faces", "blr")), t, c.o("moisture", 1.5)).ok_or_else(|| Refusal::inconsistent(&["b", "h"]))?;
    let (side, bot) = (field.side_depth(500.0) * 1000.0, field.bottom_depth(500.0) * 1000.0);
    let theta_s = field.at(ybar / 1000.0, zbar / 1000.0);
    let ks = ks_theta(theta_s);
    let mut section = Sec::rect(b, h, conc(fck), fck, fyk);
    section.bars = vec![Bar { y: ybar, z: zbar, a: as_ }];
    let ring: Vec<(f64, f64)> = field.isotherm_ring(500.0, 72).iter().map(|p| (p.0 * 1000.0, p.1 * 1000.0)).collect();
    let mrd = if ring.len() >= 3 { fire_field::reduced_section(&section, ring, &field, fyk, false).m_rd_y(0.0).map_or(0.0, |r| r.0) } else { 0.0 };
    let mut v = vec![
        Outcome::mm("az", "Damaged zone a_z at the sides", "Geschädigte Zone a_z seitlich", side, Steps::new("500 °C isotherm", "500-°C-Isotherme")),
        Outcome::mm("a500", "500 °C isotherm depth at the bottom", "Tiefe 500-°C-Isotherme unten", bot, "".into()),
        Outcome::num("theta_s", "Bar temperature (°C)", "Stabtemperatur (°C)", theta_s, Steps::new("bilinear in the field", "bilinear im Feld")),
        Outcome::num("ks", "k_s(θ_s)", "k_s(θ_s)", ks, Steps::new("Table 3.2a", "Tabelle 3.2a")),
        Outcome::nmm("m_rd_fi", "M_Rd,fi", "M_Rd,fi", mrd, Steps::new("strain compatibility on the section inside the 500 °C isotherm, bar area k_s A_s", "Dehnungsverträglichkeit am Querschnitt innerhalb der 500-°C-Isotherme, Stabfläche k_s A_s")),
    ];
    if let Some(m) = c.opt("m_ed_fi") { v.push(Outcome::moment("util", "Fire bending utilisation", "Biegeausnutzung im Brandfall", m, mrd, "M_Ed,fi ≤ M_Rd,fi".into())); }
    Ok(v)
}

pub fn r04(c: &Case) -> R {
    let (w, tm) = (c.pos("w")?, c.pos("theta_m")?);
    let th = c.l("zone_theta")?;
    let n = th.len() as f64;
    let kcm = (1.0 - 0.2 / n) / n * th.iter().map(|t| kc_theta(*t)).sum::<f64>();
    let az = w * (1.0 - (kcm / kc_theta(tm)).powf(c.ndp("ndp.en1992.fire-zone-exponent")));
    let mut v = vec![Outcome::num("kc_m", "k_c,m", "k_c,m", kcm, Steps::new(format!("{} zones", n), format!("{} Zonen", n))), Outcome::mm("az", "Damage thickness a_z", "Schädigungstiefe a_z", az, "w (1 − (k_c,m/k_c(θ_M))^e)".into())];
    if let Some(b) = c.opt("b") { v.push(Outcome::mm("b_red", "Reduced width b'", "Reduzierte Breite b'", b - 2.0 * az, "b − 2 a_z".into())); }
    Ok(v)
}

/// 🔥️ One bending direction of the column in fire: the depth `over` of the reduced section in the bending plane, the width `beside` it, the effective length and the first-order eccentricity (mm); half of the steel lies at each side, `edge` from it.
struct FireDirection {
    over: f64,
    beside: f64,
    length: f64,
    e0: f64,
    edge: f64,
}

impl FireDirection {
    /// 🔥️ The slenderness, the resistance (N·mm), the second-order eccentricity (mm) and the design moment (N·mm) at the normal force `ned`; `None` when the section cannot carry it.
    fn at(&self, ned: f64, fck: f64, fyd: f64, steel: f64) -> Option<(f64, f64, f64, f64)> {
        let mut s = Sec::rect(self.beside, self.over, conc(fck), fck, fyd);
        s.bars = [-1.0, 1.0].map(|side| Bar { y: 0.0, z: side * (self.over / 2.0 - self.edge), a: steel / 2.0 }).to_vec();
        let curvature = fyd / 200000.0 / (0.45 * (self.over / 2.0 + self.over / 4.0));
        let e2 = curvature * self.length * self.length / std::f64::consts::PI.powi(2);
        let (m_rd, _) = s.m_rd_y(ned)?;
        Some((self.length / (self.over / 12.0f64.sqrt()), m_rd, e2, ned * (self.e0 + e2)))
    }
}

/// 🔥️ The column in fire by the reduced section, over the depth h with l_0,fi and e_0 and over the width b with its own l_0,fi,b; without the second length nothing is stated over b and the missing input is noted.
pub fn r05(c: &Case) -> R {
    let (b, h, fck, as_) = (c.pos("b")?, c.pos("h")?, c.pos("fck")?, c.pos("as")?);
    let (ned, l0, e0) = (c.pos("n_ed_fi")?, c.pos("l0_fi")?, c.o("e0", 0.0));
    let az = c.o("az", 0.0);
    let fyd = c.o("fyk", 500.0) * c.o("ks", 1.0);
    let edge = c.o("a", 40.0) - az;
    let (br, hr) = (b - 2.0 * az, h - 2.0 * az);
    let refused = || Refusal::exceeded("resistance.normal-force-fire", &["n_ed_fi"], "The section cannot carry the normal force N_Ed,fi in fire", "Der Querschnitt kann die Normalkraft N_Ed,fi im Brandfall nicht aufnehmen");
    let (lambda, m_rd, e2, m_ed) = FireDirection { over: hr, beside: br, length: l0, e0, edge }.at(ned, fck, fyd, as_).ok_or_else(refused)?;
    let mut v = vec![
        Outcome::num("lambda_fi", "Slenderness at fire λ_fi", "Schlankheit im Brandfall λ_fi", lambda, "l_0,fi/i".into()),
        Outcome::length("lambda_limit", "Slenderness (limit 80)", "Schlankheit (Grenze 80)", lambda, 80.0, "λ_fi ≤ 80".into()),
        Outcome::nmm("m_rd_fi", "M_Rd,fi(N_Ed,fi)", "M_Rd,fi(N_Ed,fi)", m_rd, Steps::new("strain compatibility on the reduced section", "Dehnungsverträglichkeit am reduzierten Querschnitt")),
        Outcome::moment("util", "Column fire utilisation", "Stützen-Brandausnutzung", m_ed, m_rd, bilingual(|f, _| format!("e2 = {}", f(e2)))),
    ];
    if c.noted("l0_fi_b").is_some() {
        let (lambda, m_rd, e2, m_ed) = FireDirection { over: br, beside: hr, length: c.pos("l0_fi_b")?, e0: 0.0, edge }.at(ned, fck, fyd, as_).ok_or_else(refused)?;
        v.push(Outcome::length("lambda_limit_b", "Slenderness over the width b (limit 80)", "Schlankheit über die Breite b (Grenze 80)", lambda, 80.0, "λ_fi,b = l_0,fi,b/i ≤ 80".into()));
        v.push(Outcome::moment("util_b", "Column fire utilisation over the width b", "Stützen-Brandausnutzung über die Breite b", m_ed, m_rd, Steps::new(format!("e2 = {}, half of A_s at each side", f(e2)), format!("e2 = {}, je die Hälfte von A_s an jeder Seite", f_de(e2)))));
    }
    Ok(v)
}

pub fn r06(c: &Case) -> R {
    let (gk, qk) = (c.pos("gk")?, c.o("qk", 0.0));
    let psi = c.o("psi_fi", 0.5);
    let (gg, gq) = (c.o("gamma_g", c.ndp("ndp.en1990.gG_sup.str.A1")), c.o("gamma_q", c.ndp("ndp.en1990.gQ.str.A1")));
    let eta = (gk + psi * qk) / (gg * gk + gq * qk);
    Ok(vec![Outcome::num("eta_fi", "Reduction factor η_fi", "Abminderungsfaktor η_fi", eta, "(G + ψ Q)/(γ_G G + γ_Q Q)".into()), Outcome::n("e_d_fi", "E_d,fi", "E_d,fi", gk + psi * qk, Steps::new("γ_GA = 1.0", "γ_GA = 1,0"))])
}

pub fn r08(c: &Case) -> R {
    let fck = c.pos("fck")?;
    let spall = fck > 80.0;
    Ok(vec![Outcome::num("spalling_risk", "Explosive spalling risk (1 = yes)", "Gefahr abplatzender Betondeckung (1 = ja)", if spall { 1.0 } else { 0.0 }, Steps::new("f_ck > C80/95: check or provide polypropylene fibres ≥ 2 kg/m³", "f_ck > C80/95: nachweisen oder Polypropylenfasern ≥ 2 kg/m³ vorsehen")), Outcome::mm("axis_add", "Additional axis distance", "Zusätzlicher Achsabstand", if fck >= 70.0 { c.ndp("ndp.en1992.spalling-add-mm") } else { 0.0 }, "f_ck ≥ 70 MPa".into())])
}

/// 🗂 Entries of this domain.
pub const ENTRIES: &[Entry] = &[
    entry_of("R-01", "DIN EN 1992-1-2", "5", "Tabulated fire resistance", "Tabellenverfahren", &["kind", "sub", "r_class", "mu_fi", "l0_fi", "width", "dim", "a", "fck"], &["ndp.en1992.fire-tables", "ndp.en1992.spalling-add-mm"], r01),
    entry_of("D-06", "DIN EN 1992-1-2", "5", "Cover for fire (axis distance)", "Betondeckung für Brand (Achsabstand)", &["kind", "sub", "r_class", "mu_fi", "l0_fi", "width", "dim", "a", "fck"], &["ndp.en1992.fire-tables", "ndp.en1992.spalling-add-mm"], r01),
    entry_of("M-13", "DIN EN 1992-1-2", "3", "Elevated temperature factors", "Faktoren bei erhöhter Temperatur", &["theta"], &["ndp.en1992.fire-ks-kc"], r07),
    entry_of("R-02", "DIN EN 1992-1-2", "A", "Temperature field", "Temperaturfeld", &["b", "h", "t_min", "faces", "moisture", "point_y", "point_z"], &["ndp.en1992.fire-ks-kc"], r02),
    entry_of("R-03", "DIN EN 1992-1-2", "B.1", "500 °C isotherm method", "Isothermenmethode", &["b", "h", "t_min", "fck", "fyk", "as", "a", "bar_y", "bar_z", "faces", "m_ed_fi"], &["ndp.en1992.fire-ks-kc"], r03),
    entry_of("R-04", "DIN EN 1992-1-2", "B.2", "Zone method", "Zonenmethode", &["w", "theta_m", "zone_theta", "b"], &["ndp.en1992.fire-ks-kc", "ndp.en1992.fire-zone-exponent"], r04),
    entry_of("R-05", "DIN EN 1992-1-2", "C.3", "Column in fire", "Stütze im Brandfall", &["b", "h", "fck", "as", "n_ed_fi", "l0_fi", "l0_fi_b", "e0", "az", "a", "ks", "fyk"], &["ndp.en1992.fire-ks-kc"], r05),
    entry_of("R-06", "DIN EN 1992-1-2", "2.4", "Fire action and load combination", "Brandeinwirkung und Kombination", &["gk", "qk", "psi_fi", "gamma_g", "gamma_q"], &[], r06),
    entry_of("R-07", "DIN EN 1992-1-2", "3", "Material properties at elevated temperature", "Baustoffeigenschaften bei erhöhter Temperatur", &["theta"], &["ndp.en1992.fire-ks-kc"], r07),
    entry_of("R-08", "DIN EN 1992-1-2", "4.5", "Spalling, shear, torsion and anchorage in fire", "Abplatzen, Querkraft, Torsion und Verankerung im Brandfall", &["fck"], &["ndp.en1992.spalling-add-mm"], r08),
];
