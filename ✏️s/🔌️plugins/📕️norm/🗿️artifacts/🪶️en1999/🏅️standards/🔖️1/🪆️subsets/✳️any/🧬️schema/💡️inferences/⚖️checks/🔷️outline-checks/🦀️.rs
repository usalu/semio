//! 🔷️ EN 1999 free section outline: polygon with holes, its section properties, the strip-model class and effective section, and the cross-section and buckling checks of members on a `free` section.

use super::*;
use semio_s_artifact_norm_en1999_model::{PlateElement, SectionVertex};
use semio_s_plugin_norm_compliance::CheckStatus;

//#region 🔖️ComplianceHelpers
type Pt = (f64, f64);

/// 🔷️ One closed ring of the outline in vertex order; `elements[i]` names the plate element of the edge from `points[i]` to the next point and `ids[i]` the vertex of the document.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring { pub name: String, pub points: Vec<Pt>, pub elements: Vec<String>, pub ids: Vec<String> }

/// 🔷️ Section properties of the polygon about its centroid (y horizontal, z vertical; I_y = ∫z² dA).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolyProps { pub a: f64, pub yg: f64, pub zg: f64, pub iy: f64, pub iz: f64, pub iyz: f64, pub wy: f64, pub wz: f64 }

/// 🔷️ Class and effective section of the outline under the strip model of local buckling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effective { pub class: part_1_1::SectionClass, pub a: f64, pub iy: f64, pub iz: f64, pub wy: f64, pub wz: f64, pub governing: f64, pub limit: f64 }

pub fn is_free(section: &AluminiumSection) -> bool { section.kind == semio_s_artifact_norm_en1999_model::SectionKind::Free }

/// 🏷️ The ring name the outline checks and the scene use.
fn ring_name(ring: semio_s_artifact_norm_en1999_model::OutlineRing) -> &'static str {
    match ring {
        semio_s_artifact_norm_en1999_model::OutlineRing::Outer => "outer",
        semio_s_artifact_norm_en1999_model::OutlineRing::Hole => "hole",
    }
}

/// 🔷️ The rings of one section in order of first appearance.
pub fn rings(vertices: &[SectionVertex], section_id: &str) -> Vec<Ring> {
    let mut out: Vec<Ring> = Vec::new();
    for v in vertices.iter().filter(|v| v.section_id == section_id) {
        match out.iter_mut().find(|r| r.name == ring_name(v.ring)) {
            Some(r) => { r.points.push((v.y, v.z)); r.elements.push(v.element_id.clone()); r.ids.push(v.id.clone()); }
            None => out.push(Ring { name: ring_name(v.ring).to_owned(), points: vec![(v.y, v.z)], elements: vec![v.element_id.clone()], ids: vec![v.id.clone()] }),
        }
    }
    out
}

fn cross(p: Pt, q: Pt) -> f64 { p.0 * q.1 - q.0 * p.1 }

/// 🔷️ `[A, ∫y dA, ∫z dA, ∫z² dA, ∫y² dA, ∫yz dA]` of one ring by the shoelace sums, oriented to a positive area.
pub fn ring_moments(points: &[Pt]) -> [f64; 6] {
    let n = points.len();
    let mut m = [0.0; 6];
    for i in 0..n {
        let (p, q) = (points[i], points[(i + 1) % n]);
        let c = cross(p, q);
        m[0] += c / 2.0;
        m[1] += (p.0 + q.0) * c / 6.0;
        m[2] += (p.1 + q.1) * c / 6.0;
        m[3] += (p.1 * p.1 + p.1 * q.1 + q.1 * q.1) * c / 12.0;
        m[4] += (p.0 * p.0 + p.0 * q.0 + q.0 * q.0) * c / 12.0;
        m[5] += (p.0 * q.1 + 2.0 * p.0 * p.1 + 2.0 * q.0 * q.1 + q.0 * p.1) * c / 24.0;
    }
    if m[0] < 0.0 { for v in &mut m { *v = -*v; } }
    m
}

/// 🔷️ Properties of the outer ring minus the holes.
pub fn polygon_props(outer: &[Pt], holes: &[&[Pt]]) -> PolyProps {
    let mut m = ring_moments(outer);
    for h in holes {
        let hm = ring_moments(h);
        for i in 0..6 { m[i] -= hm[i]; }
    }
    let a = m[0].max(1e-300);
    let (yg, zg) = (m[1] / a, m[2] / a);
    let (iy, iz, iyz) = (m[3] - a * zg * zg, m[4] - a * yg * yg, m[5] - a * yg * zg);
    let zmax = outer.iter().map(|p| (p.1 - zg).abs()).fold(1e-300, f64::max);
    let ymax = outer.iter().map(|p| (p.0 - yg).abs()).fold(1e-300, f64::max);
    PolyProps { a: m[0], yg, zg, iy, iz, iyz, wy: iy / zmax, wz: iz / ymax }
}

fn orient(a: Pt, b: Pt, c: Pt) -> f64 { (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) }

/// 📏️ Distance [m] below which two outline points count as one.
const SAME_POINT: f64 = 1.0e-9;

fn on_segment(a: Pt, b: Pt, p: Pt) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy);
    let along = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length.max(1e-300);
    orient(a, b, p).abs() <= SAME_POINT * length && along >= -SAME_POINT && along <= length + SAME_POINT
}

/// ✂️ Whether two edges share a point, by crossing or by touching.
fn meet(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let crossing = orient(a, b, c).signum() != orient(a, b, d).signum() && orient(c, d, a).signum() != orient(c, d, b).signum();
    crossing && orient(a, b, c) != 0.0 && orient(a, b, d) != 0.0 || on_segment(a, b, c) || on_segment(a, b, d) || on_segment(c, d, a) || on_segment(c, d, b)
}

/// 🔗️ The edges `(from, to)` of a ring as vertex indices, without the ones of no length.
fn edges(ring: &Ring) -> Vec<(usize, usize)> {
    let p = &ring.points;
    let mut kept: Vec<usize> = Vec::new();
    for i in 0..p.len() {
        if kept.last().is_none_or(|&k| (p[i].0 - p[k].0).hypot(p[i].1 - p[k].1) > SAME_POINT) { kept.push(i); }
    }
    while kept.len() > 1 && (p[kept[0]].0 - p[kept[kept.len() - 1]].0).hypot(p[kept[0]].1 - p[kept[kept.len() - 1]].1) <= SAME_POINT { kept.pop(); }
    (0..kept.len()).map(|k| (kept[k], kept[(k + 1) % kept.len()])).collect()
}

/// ✂️ The first two edges of a ring that cross, touch or fold back on each other.
fn self_meeting(ring: &Ring) -> Option<((usize, usize), (usize, usize))> {
    let (p, all) = (&ring.points, edges(ring));
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            let ((a, b), (c, d)) = (all[i], all[j]);
            let folded = |start: usize, shared: usize, end: usize| on_segment(p[start], p[shared], p[end]) || on_segment(p[shared], p[end], p[start]);
            let bad = if b == c { folded(a, b, d) } else if d == a { folded(c, a, b) } else { meet(p[a], p[b], p[c], p[d]) };
            if bad { return Some((all[i], all[j])); }
        }
    }
    None
}

fn contains(poly: &[Pt], pt: Pt) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > pt.1) != (b.1 > pt.1) && pt.0 < (b.0 - a.0) * (pt.1 - a.1) / (b.1 - a.1) + a.0 { inside = !inside; }
    }
    inside
}

/// 🚫️ Why an outline is no possible section, in English and German, and the vertex to look at where one is to blame.
#[derive(Clone, Debug, PartialEq)]
pub struct OutlineProblem { pub en: String, pub de: String, pub vertex: Option<String> }

impl OutlineProblem {
    fn at(ring: &Ring, vertex: Option<usize>, en: String, de: String) -> Self { Self { en, de, vertex: vertex.map(|i| ring.ids[i].clone()) } }
}

/// 🔤️ The edge of a ring by its two vertices, in English and German.
fn edge_name(ring: &Ring, edge: (usize, usize)) -> (String, String) {
    (format!("the edge from '{}' to '{}'", ring.ids[edge.0], ring.ids[edge.1]), format!("die Kante von '{}' nach '{}'", ring.ids[edge.0], ring.ids[edge.1]))
}

/// 🔷️ Why the outline is not a valid polygon with holes: no outer ring, a ring with fewer than three or non-finite vertices, zero area, a ring that crosses or touches itself, or a hole that crosses, touches or leaves the outer ring.
pub fn problem(rings: &[Ring]) -> Option<OutlineProblem> {
    let Some(outer) = rings.iter().find(|r| r.name == "outer") else {
        return Some(OutlineProblem { en: "the outer boundary is missing".into(), de: "die Außenkontur fehlt".into(), vertex: None });
    };
    for r in rings {
        let (ring, ring_de) = if r.name == "outer" { ("the outer ring", "der Außenring") } else { ("the hole", "das Loch") };
        if r.points.len() < 3 { return Some(OutlineProblem::at(r, r.points.len().checked_sub(1), format!("{ring} has fewer than three vertices"), format!("{ring_de} hat weniger als drei Knoten"))); }
        if let Some(i) = r.points.iter().position(|p| !p.0.is_finite() || !p.1.is_finite()) { return Some(OutlineProblem::at(r, Some(i), format!("{ring} has the non-finite vertex '{}'", r.ids[i]), format!("{ring_de} hat den nicht endlichen Knoten '{}'", r.ids[i]))); }
        if ring_moments(&r.points)[0] <= 1e-18 { return Some(OutlineProblem::at(r, Some(0), format!("{ring} encloses no area"), format!("{ring_de} schließt keine Fläche ein"))); }
        if let Some((one, other)) = self_meeting(r) {
            let ((one_en, one_de), (other_en, other_de)) = (edge_name(r, one), edge_name(r, other));
            return Some(OutlineProblem::at(r, Some(one.0), format!("{ring} crosses or touches itself: {one_en} meets {other_en}"), format!("{ring_de} schneidet oder berührt sich selbst: {one_de} trifft {other_de}")));
        }
    }
    for h in rings.iter().filter(|r| r.name != "outer") {
        let met = edges(h).into_iter().find_map(|e| edges(outer).into_iter().find(|o| meet(h.points[e.0], h.points[e.1], outer.points[o.0], outer.points[o.1])).map(|o| (e, o)));
        if let Some((e, o)) = met {
            let ((hole_en, hole_de), (outer_en, outer_de)) = (edge_name(h, e), edge_name(outer, o));
            return Some(OutlineProblem::at(h, Some(e.0), format!("the hole crosses or touches the outer ring: {hole_en} meets {outer_en}"), format!("das Loch schneidet oder berührt den Außenring: {hole_de} trifft {outer_de}")));
        }
        if !contains(&outer.points, h.points[0]) { return Some(OutlineProblem::at(h, Some(0), format!("the hole lies outside the outer ring at vertex '{}'", h.ids[0]), format!("das Loch liegt am Knoten '{}' außerhalb des Außenrings", h.ids[0]))); }
    }
    None
}

/// 🔦️ Thickness of the wall behind the middle of `edge`: the distance along the inward normal to the next edge of the outline.
fn wall_behind(rings: &[Ring], ring: &Ring, edge: (usize, usize)) -> f64 {
    let (a, b) = (ring.points[edge.0], ring.points[edge.1]);
    let length = (b.0 - a.0).hypot(b.1 - a.1);
    let turning: f64 = (0..ring.points.len()).map(|i| cross(ring.points[i], ring.points[(i + 1) % ring.points.len()])).sum();
    let side = if (turning > 0.0) == (ring.name == "outer") { 1.0 } else { -1.0 };
    let (middle, inward) = ((0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1)), (-side * (b.1 - a.1) / length, side * (b.0 - a.0) / length));
    let hits = |(c, d): (Pt, Pt)| {
        let along = (d.0 - c.0, d.1 - c.1);
        let turn = cross(inward, along);
        if turn.abs() <= 1e-12 * along.0.hypot(along.1) { return None; }
        let from = (c.0 - middle.0, c.1 - middle.1);
        let (distance, share) = (cross(from, along) / turn, cross(from, inward) / turn);
        (distance > SAME_POINT && (-1e-9..=1.0 + 1e-9).contains(&share)).then_some(distance)
    };
    rings.iter().flat_map(|r| edges(r).into_iter().map(move |(c, d)| (r.points[c], r.points[d]))).filter_map(hits).fold(f64::INFINITY, f64::min)
}

/// 🔷️ Why a `free` section cannot be calculated: a [`problem`] of its outline, or an edge whose plate element is thicker than the wall behind the middle of that edge. The strip model would then deduct more plate for local buckling than the outline has, down to a negative section modulus.
pub fn free_problem(section: &AluminiumSection, rings: &[Ring]) -> Option<OutlineProblem> {
    const ROUNDING: f64 = 0.01;
    problem(rings).or_else(|| {
        rings.iter().flat_map(|r| edges(r).into_iter().map(move |e| (r, e))).find_map(|(ring, edge)| {
            let element = section.elements.iter().find(|e| !e.id.is_empty() && e.id == ring.elements[edge.0])?;
            let wall = wall_behind(rings, ring, edge);
            if element.thickness <= wall * (1.0 + ROUNDING) { return None; }
            let (en, de) = edge_name(ring, edge);
            Some(OutlineProblem::at(
                ring,
                Some(edge.0),
                format!("{en} names the plate element '{}' of {:.1} mm, but the wall behind its middle is only {:.1} mm thick", element.id, element.thickness * 1e3, wall * 1e3),
                format!("{de} nennt das Blechelement '{}' mit {} mm, die Wand hinter ihrer Mitte ist aber nur {} mm dick", element.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", element.thickness * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", wall * 1e3))),
            ))
        })
    })
}

/// 🚫️ The one row of a member whose free outline is impossible: it fails, names the vertex and stands for every check of the member.
fn refused_member(member: &AluminiumMember, section: &AluminiumSection, problem: &OutlineProblem, annex: AnnexChoice) -> CheckResult {
    let title = loc("Outline of the member's section", "Umriss des Bauteilquerschnitts");
    let path = problem.vertex.as_ref().map_or_else(|| format!("sections[id={}].kind", section.id), |id| format!("outlineVertices[id={id}].y"));
    let subject = SubjectRef::new(&member.id, path, title.clone());
    CheckResult::assess(format!("en1999.ref.input.outline.{}", member.id), "DIN EN 1999-1-1", clause("6.1"), subject.clone(), title)
        .status(CheckStatus::Fail)
        .annex(annex)
        .explanation(loc(&format!("Outline of section '{}': {}. This is no possible section, so nothing of '{}' is calculated.", section.id, problem.en, member.id), &format!("Umriss des Querschnitts '{}': {}. Das ist kein möglicher Querschnitt, daher wird für '{}' nichts berechnet.", section.id, problem.de, member.id)))
        .remedy(Remedy::advisory(subject, loc("Correct the outline vertices or the thickness of the plate element.", "Umrissknoten oder Dicke des Blechelements berichtigen.")))
        .build()
}

/// 🔷️ Properties of the whole outline; `None` when it is not a valid polygon.
pub fn outline_props(rings: &[Ring]) -> Option<PolyProps> {
    if problem(rings).is_some() { return None; }
    let outer = rings.iter().find(|r| r.name == "outer")?;
    let holes: Vec<&[Pt]> = rings.iter().filter(|r| r.name != "outer").map(|r| r.points.as_slice()).collect();
    Some(polygon_props(&outer.points, &holes))
}

/// 🔷️ Class and effective section: every edge that names a plate element is classified with its edge length as b and the element thickness as t; a class-4 edge loses (1 − ρ_c)·b·t and a welded one at least (1 − `rho_haz`)·b·t, because an outline does not say where on the edge the weld lies, at its midpoint (own inertia of the lost strip included).
pub fn effective(section: &AluminiumSection, props: &PolyProps, rings: &[Ring], f_o_pa: f64, class_a: bool, eta: f64, rho_haz: f64) -> Effective {
    let (mut class, mut governing, mut limit) = (part_1_1::SectionClass::Class1, 0.0, f64::INFINITY);
    let (mut lost, mut sy, mut sz, mut izz, mut iyy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for ring in rings {
        let n = ring.points.len();
        for i in 0..n {
            let Some(el) = section.elements.iter().find(|e| !ring.elements[i].is_empty() && e.id == ring.elements[i]) else { continue };
            let (p, q) = (ring.points[i], ring.points[(i + 1) % n]);
            let len = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();
            let edge = PlateElement { width: len, ..el.clone() };
            let b_eps = part_1_1::element_beta_over_eps(&edge, f_o_pa, eta);
            let outstand = part_1_1::behaves_outstand(&edge);
            let lim = part_1_1::class_limits(class_a, outstand, edge.welded);
            let c = part_1_1::class_of(b_eps, lim);
            if c > class || (c == class && b_eps / lim[2] > governing / limit) { governing = b_eps; limit = lim[2]; }
            class = class.max(c);
            let rho = part_1_1::rho_c(b_eps, class_a, outstand, edge.welded);
            let da = (1.0 - if edge.welded { rho.min(rho_haz) } else { rho }) * len * el.thickness;
            if da <= 0.0 || len <= 0.0 { continue; }
            let (ym, zm) = (0.5 * (p.0 + q.0), 0.5 * (p.1 + q.1));
            let (cs, sn) = ((q.0 - p.0) / len, (q.1 - p.1) / len);
            lost += da;
            sy += da * ym;
            sz += da * zm;
            iyy += da * (zm * zm + (len * len * sn * sn + el.thickness * el.thickness * cs * cs) / 12.0);
            izz += da * (ym * ym + (len * len * cs * cs + el.thickness * el.thickness * sn * sn) / 12.0);
        }
    }
    let a = (props.a - lost).max(1e-300);
    let (yg, zg) = ((props.a * props.yg - sy) / a, (props.a * props.zg - sz) / a);
    let iy = (props.iy + props.a * props.zg * props.zg - iyy) - a * zg * zg;
    let iz = (props.iz + props.a * props.yg * props.yg - izz) - a * yg * yg;
    let outer: Vec<Pt> = rings.iter().find(|r| r.name == "outer").map(|r| r.points.clone()).unwrap_or_default();
    let zmax = outer.iter().map(|p| (p.1 - zg).abs()).fold(1e-300, f64::max);
    let ymax = outer.iter().map(|p| (p.0 - yg).abs()).fold(1e-300, f64::max);
    Effective { class, a, iy, iz, wy: iy / zmax, wz: iz / ymax, governing, limit }
}

fn section_subject(section: &AluminiumSection, field: &str) -> SubjectRef {
    SubjectRef::new(&section.id, format!("sections[id={}].{field}", section.id), loc(&format!("Section {}", section.id), &format!("Querschnitt {}", section.id)))
}

/// 🔷️ Validity of the outline and its section properties against the parametric section (or reported for a `free` section).
pub fn check_outline(section: &AluminiumSection, vertices: &[SectionVertex], annex: AnnexChoice) -> Vec<CheckResult> {
    let rs = rings(vertices, &section.id);
    if rs.is_empty() {
        if !is_free(section) { return Vec::new(); }
        return vec![CheckResult::assess(format!("en1999.ref.outline.{}", section.id), "DIN EN 1999-1-1", clause("6.1"), section_subject(section, "kind"), loc("Free section outline", "Freier Querschnittsumriss"))
            .status(CheckStatus::Fail)
            .explanation(loc(&format!("Section {} is a free outline but has no outline vertices.", section.id), &format!("Querschnitt {} ist ein freier Umriss, hat aber keine Umrissknoten.", section.id)))
            .annex(annex)
            .remedy(Remedy::one_of(section_subject(section, "kind"), vec!["extrudedI".into(), "rhs".into(), "box".into(), "channel".into(), "angle".into(), "tube".into()], loc("Use a parametric kind or add outline vertices.", "Parametrische Art wählen oder Umrissknoten ergänzen.")))
            .build()];
    }
    if let Some(OutlineProblem { en, de, vertex }) = if is_free(section) { free_problem(section, &rs) } else { problem(&rs) } {
        let title = loc("Free section outline", "Freier Querschnittsumriss");
        let subject = vertex.map_or_else(|| section_subject(section, "kind"), |id| SubjectRef::new(&section.id, format!("outlineVertices[id={id}].y"), title.clone()));
        return vec![CheckResult::assess(format!("en1999.ref.outline.{}", section.id), "DIN EN 1999-1-1", clause("6.1"), subject, title)
            .status(CheckStatus::Fail)
            .explanation(loc(&format!("Outline of section {}: {en}.", section.id), &format!("Umriss des Querschnitts {}: {de}.", section.id)))
            .annex(annex)
            .remedy(Remedy::one_of(section_subject(section, "kind"), vec!["extrudedI".into(), "rhs".into(), "box".into(), "channel".into(), "angle".into(), "tube".into()], loc("Use a parametric kind until the outline is a valid polygon with holes.", "Parametrische Art wählen, bis der Umriss ein gültiges Polygon mit Löchern ist.")))
            .build()];
    }
    let Some(p) = outline_props(&rs) else { return Vec::new() };
    let mut out = Vec::new();
    let skew = outline_skew(&p);
    let mut info = CheckResult::assess(format!("en1999.6.1.outline.props.{}", section.id), "DIN EN 1999-1-1", clause("6.1"), section_subject(section, "kind"), loc("Section properties of the outline", "Querschnittswerte des Umrisses"))
        .status(if skew > OUTLINE_SKEW { CheckStatus::Warning } else { CheckStatus::Info })
        .annex(annex)
        .explanation(loc(
            &format!("A = {:.1} mm², centroid ({:.1}, {:.1}) mm, I_y = {:.4e} mm⁴, I_z = {:.4e} mm⁴, I_yz = {:.3e} mm⁴{}.", p.a * 1e6, p.yg * 1e3, p.zg * 1e3, p.iy * 1e12, p.iz * 1e12, p.iyz * 1e12, if skew > OUTLINE_SKEW { "; the section is not symmetric, the principal axes are not rotated here" } else { "" }),
            &format!("A = {} mm², Schwerpunkt ({}; {}) mm, I_y = {} mm⁴, I_z = {} mm⁴, I_yz = {} mm⁴{}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p.a * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p.yg * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p.zg * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4e}", p.iy * 1e12)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4e}", p.iz * 1e12)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", p.iyz * 1e12)), if skew > OUTLINE_SKEW { "; der Querschnitt ist unsymmetrisch, die Hauptachsen werden hier nicht gedreht" } else { "" })));
    if skew > OUTLINE_SKEW { info = info.remedy(Remedy::advisory(section_subject(section, "kind"), loc("Make the outline symmetric about a centroidal axis (edit the outline points).", "Umriss symmetrisch zu einer Schwerachse gestalten (Umrisspunkte ändern)."))); }
    out.push(info.build());
    if is_free(section) {
        if let Some(k) = free_constants(section, &rs, &p) {
            out.push(torsion_info(section, &p, &k, annex));
        }
        if !names_plate_elements(section, &rs) {
            out.push(CheckResult::assess(format!("en1999.6.1.4.outline.unclassified.{}", section.id), "DIN EN 1999-1-1", clause("6.1.4"), section_subject(section, "elements"), loc("Plate elements of the outline", "Blechelemente des Umrisses"))
                .status(CheckStatus::UnverifiedBasis)
                .annex(annex)
                .explanation(loc(&format!("No edge of the outline of section {} names a plate element, so the section counts as class 1 and local buckling is not checked.", section.id), &format!("Keine Kante des Umrisses von Querschnitt {} nennt ein Blechelement, daher gilt der Querschnitt als Klasse 1 und örtliches Beulen wird nicht nachgewiesen.", section.id)))
                .remedy(Remedy::advisory(section_subject(section, "elements"), loc("Name the plate element of every slender edge; a solid section needs none.", "Blechelement jeder schlanken Kante angeben; ein Vollquerschnitt braucht keines.")))
                .build());
        }
    }
    if is_free(section) {
        out.push(CheckResult::assess(format!("en1999.6.1.outline.match.{}", section.id), "DIN EN 1999-1-1", clause("6.1"), section_subject(section, "kind"), loc("Outline against the parametric section", "Umriss gegen den parametrischen Querschnitt"))
            .annex(annex)
            .not_applicable(loc("The polygon defines a free section, so there is no parametric section to compare it with.", "Das Polygon definiert einen freien Querschnitt, daher gibt es keinen parametrischen Querschnitt zum Vergleich."))
            .build());
    }
    if !is_free(section) {
        let parametric = part_1_1::section_geometry(section).0;
        if parametric > 0.0 {
            let rel = (p.a - parametric).abs() / parametric;
            let mut c = CheckResult::assess(format!("en1999.6.1.outline.match.{}", section.id), "DIN EN 1999-1-1", clause("6.1"), section_subject(section, "kind"), loc("Outline against the parametric section", "Umriss gegen den parametrischen Querschnitt"))
                .informative(q_dim(rel))
                .annex(annex)
                .explanation(loc(&format!("Polygon area {:.1} mm² against {:.1} mm² of the parametric {} ({:.1} %).", p.a * 1e6, parametric * 1e6, english_name(&section.kind), rel * 100.0), &format!("Polygonfläche {} mm² gegen {} mm² des parametrischen Querschnitts {} ({} %).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p.a * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", parametric * 1e6)), german_name(&section.kind), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rel * 100.0)))));
            if rel > 0.05 {
                c = c.status(CheckStatus::Warning).remedy(Remedy::one_of(section_subject(section, "kind"), vec!["free".into()], loc("Let the polygon define the section (kind free).", "Das Polygon den Querschnitt bestimmen lassen (Art free).")));
            }
            out.push(c.build());
        }
    }
    out
}

/// 🕳️ What the strip model of a free outline leaves out for `member`, in English and German; empty when the model covers the outline and the effects. A row that rests on a gap is open and never passes.
pub fn free_gaps(member: &AluminiumMember, section: &AluminiumSection, rs: &[Ring], props: &PolyProps) -> (String, String) {
    let mut gaps = effect_notes(member);
    if outline_skew(props) > OUTLINE_SKEW {
        gaps.0.push_str("; the section is not symmetric and its principal axes are not rotated");
        gaps.1.push_str("; der Querschnitt ist unsymmetrisch, seine Hauptachsen sind nicht gedreht");
    }
    if !names_plate_elements(section, rs) {
        gaps.0.push_str("; no outline edge names a plate element, so local buckling is not covered");
        gaps.1.push_str("; keine Umrisskante nennt ein Blechelement, örtliches Beulen ist nicht erfasst");
    }
    gaps
}

/// 📐️ Product of inertia above which an outline counts as unsymmetric, as a share of √(I_y·I_z).
const OUTLINE_SKEW: f64 = 0.05;

fn outline_skew(props: &PolyProps) -> f64 { props.iyz.abs() / (props.iy * props.iz).sqrt().max(1e-300) }

fn names_plate_elements(section: &AluminiumSection, rs: &[Ring]) -> bool { rs.iter().flat_map(|r| &r.elements).any(|id| section.elements.iter().any(|e| e.id == *id)) }

/// 🔷️ Cross-section, flexural-buckling, shear, torsion and lateral-torsional buckling checks of one member on a `free` section (I_t, I_w and the shear areas from [`free_constants`]); patch loading is not evaluated (reported as not applicable); torsional-flexural buckling and the member interaction come from [`free_stability`].
pub fn check_free_member(member: &AluminiumMember, section: &AluminiumSection, rs: &[Ring], material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    let Some(alloy) = part_1_1::resolve_alloy_for_section(&material.designation, material.product_form, section) else {
        return vec![alloy_unknown(format!("en1999.3.2.alloy.{}", member.id), &member.id, material, annex)];
    };
    if let Some(problem) = free_problem(section, rs) { return vec![refused_member(member, section, &problem, annex)]; }
    let Some(props) = outline_props(rs) else { return Vec::new() };
    let worst = semio_s_plugin_norm_compliance::record_ndp_reads(|| effective(section, &props, rs, alloy.f_o_pa, alloy.buckling_class_a, 1.0, alloy.rho_o_haz)).0;
    if [worst.a, worst.iy, worst.iz].iter().any(|value| !(*value > 1e-18)) {
        let problem = OutlineProblem { en: "the deduction for local buckling is larger than the section".into(), de: "der Abzug für örtliches Beulen ist größer als der Querschnitt".into(), vertex: None };
        return vec![refused_member(member, section, &problem, annex)];
    }
    let constants = free_constants(section, rs, &props);
    let gaps = free_gaps(member, section, rs, &props);
    let unsolved = constants.is_none().then(|| CheckResult::assess(format!("en1999.6.free.constants.{}", member.id), "DIN EN 1999-1-1", clause("6.3"), SubjectRef::new(&member.id, format!("members[id={}].sectionId", member.id), member_label(&member.id)), loc("Section constants of the free outline", "Querschnittswerte des freien Umrisses"))
        .status(CheckStatus::Fail)
        .annex(annex)
        .explanation(loc("The torsion and warping constants of the outline cannot be solved, so shear, torsion, lateral-torsional buckling and the member interaction are not checked.", "Torsions- und Wölbkonstante des Umrisses sind nicht lösbar, daher werden Querkraft, Torsion, Biegedrillknicken und die Bauteilinteraktion nicht nachgewiesen."))
        .remedy(Remedy::advisory(section_subject(section, "kind"), loc("Correct the outline points or use a parametric section kind.", "Umrisspunkte berichtigen oder eine parametrische Querschnittsart verwenden.")))
        .build());
    let mut sets: Vec<Vec<CheckResult>> = part_en1990::uls_combinations(member, &params, reliability_class).iter().map(|g| free_uls(member, section, rs, &props, constants.as_ref(), &alloy, annex, &params, g, &gaps)).collect();
    sets.push(vec![CheckResult::assess(format!("en1999.6.free.scope.{}", member.id), "DIN EN 1999-1-1", clause("6.3"), SubjectRef::new(&member.id, format!("members[id={}].sectionId", member.id), member_label(&member.id)), loc("Scope of the free-outline member check", "Umfang des Nachweises für freie Umrisse"))
        .not_applicable(loc("Patch loading is not evaluated for a free outline; the cross-section resistance, flexural buckling, torsional-flexural buckling, shear, torsion, lateral-torsional buckling and the member interaction are.", "Einzellasten werden für einen freien Umriss nicht ausgewertet; Querschnittswiderstand, Biegeknicken, Biegedrillknicken, Querkraft, Torsion, Biegedrillknicken und die Bauteilinteraktion werden es."))
        .annex(annex)
        .build()]);
    sets.extend(unsolved.map(|check| vec![check]));
    worst_by_id(sets)
}

/// ♨️ The constants with the shear areas of an outline beside welds: the whole area counts as HAZ, because an outline does not say where the weld lies.
fn shear_beside_welds(k: &FreeConstants, welded: bool, rho_o_haz: f64) -> FreeConstants {
    let share = if welded { rho_o_haz } else { 1.0 };
    FreeConstants { a_vz: k.a_vz * share, a_vy: k.a_vy * share, ..*k }
}

fn free_uls(member: &AluminiumMember, section: &AluminiumSection, rs: &[Ring], props: &PolyProps, constants: Option<&FreeConstants>, alloy: &part_1_1::AlloyProps, annex: AnnexChoice, params: &na_de::AnnexParams, gov: &part_en1990::GoverningEffects, gaps: &(String, String)) -> Vec<CheckResult> {
    let (fo, fu, g1, g2) = (alloy.f_o_pa, alloy.f_u_pa, params.gamma_m1, params.gamma_m2);
    let class_a = alloy.buckling_class_a;
    let (n, my, mz) = (gov.n_ed, gov.m_y_ed, gov.m_z_ed);
    let compression = -n / props.a.max(1e-18);
    let (s1, s2) = (compression + my.abs() / props.wy.max(1e-18), compression - my.abs() / props.wy.max(1e-18));
    let (s_max, s_min) = (s1.max(s2), s1.min(s2));
    let (eta, eta_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| if s_max > 0.0 { part_1_1::stress_gradient_eta(s_min / s_max) } else { 1.0 });
    let (eff, section_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| effective(section, props, rs, fo, class_a, eta, alloy.rho_o_haz));
    let has_haz = rs.iter().flat_map(|r| &r.elements).any(|id| section.elements.iter().any(|e| e.id == *id && e.welded));
    let (n_t_rd, net_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let whole = (props.a * fo / g1).min(part_1_1::net_section_factor() * props.a * fu / g2);
        let welded = |rho: f64, strength: f64| effective(section, props, rs, fo, class_a, eta, rho).a * strength;
        if has_haz { whole.min(welded(alloy.rho_o_haz, fo / g1)).min(welded(alloy.rho_u_haz, fu / g2)) } else { whole }
    });
    let share = local_weld(member, alloy, params);
    let n_t_rd = n_t_rd.min(props.a * share * fo / g1);
    let ((alpha, lambda_0), curve_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::buckling_curve(class_a));
    let weld_rows: Vec<&'static str> = (member.transverse_weld || has_haz).then(|| [alloy.rows.haz_yielding(), alloy.rows.haz_ultimate(), vec![alloy.rows.f_u]].concat()).unwrap_or_default();
    let rows = SharedRows {
        strength: [alloy.rows.yielding(), weld_rows.clone()].concat(),
        section: [alloy.rows.classified(), eta_rows, section_rows].concat(),
        net: [net_rows, alloy.rows.ultimate()].concat(),
        flexural: [curve_rows, weld_rows].concat(),
        ..SharedRows::default()
    };
    let tag = format!(" (ULS {}, lead {}, free outline)", gov.label(), gov.action_id);
    let tag_de = format!(" (GZT {}, führend {}, freier Umriss)", gov.label(), gov.action_id);
    let label = member_label(&member.id);
    let nc = (-n).max(0.0);
    let path = |leaf: &str| format!("members[id={}].actions[id={}].{leaf}", member.id, gov.action_id);
    let mut out = Vec::new();
    let mut push = |id: &str, sec: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl: String, p: String, rem: Vec<Remedy>| {
        let (expl, expl_de) = in_both(expl, &[("class ", "Klasse "), ("against", "gegen"), ("elastic W", "elastisches W"), ("reduced to", "gemindert auf"), ("by the shear force", "durch die Querkraft")]);
        let (assumed, u) = (AssumedLengths::of(id, LengthUse::OUTLINE, member, gov), computed.value / limit.value.max(1e-18));
        out.push(partly_covered(utilization_builder(format!("{id}.{}", member.id), "DIN EN 1999-1-1", clause(sec), SubjectRef::new(&member.id, p, label.clone()), loc(title.0, title.1), computed, limit, annex, &[gov.ndps.as_slice(), &rows.of(id, n >= 0.0)].concat(), loc(&format!("{expl}{tag}{}{}", gaps.0, assumed.note.0), &format!("{expl_de}{tag_de}{}{}", gaps.1, assumed.note.1)), [rem, assumed.remedies(member, u)].concat()), u, gaps.0.is_empty() && assumed.open.is_empty()).build());
    };
    let el_class = if eff.limit.is_finite() { format!("class {}, β/ε = {:.2} against {:.1}", eff.class as u8, eff.governing, eff.limit) } else { format!("class {}", eff.class as u8) };
    let n_c_rd = eff.a.min(props.a * share) * fo / g1;
    let (n_abs, n_rd, title) = if n >= 0.0 { (n, n_t_rd, ("Tension resistance N_t,Rd (yield, net/HAZ ultimate)", "Zugwiderstand N_t,Rd (Fließen, Netto/WEZ-Bruch)")) } else { (-n, n_c_rd, ("Compression resistance N_c,Rd (A_eff, HAZ)", "Druckwiderstand N_c,Rd (A_eff, WEZ)")) };
    let rem = leaf_remedies("members", &member.id, &member.actions, n_abs / n_rd.max(1e-18), &label, "Reduce the axial force", "Normalkraft senken", &[("nK", n)]);
    push("en1999.6.2.3.n", "6.2.3", title, q_force(n_abs), q_force(n_rd), format!("N_Ed = {:.1} kN, N_t,Rd = {:.1} kN, N_c,Rd = {:.1} kN (A_eff = {:.1} mm², {el_class})", n / 1e3, n_t_rd / 1e3, n_c_rd / 1e3, eff.a * 1e6), path("nK"), rem);
    let w_y = if has_haz || eff.class == part_1_1::SectionClass::Class4 { eff.wy } else { props.wy }.min(props.wy * share);
    let w_z = if has_haz || eff.class == part_1_1::SectionClass::Class4 { eff.wz } else { props.wz }.min(props.wz * share);
    let (m_rd_y, m_rd_z) = (w_y * fo / g1, w_z * fo / g1);
    let rem = leaf_remedies("members", &member.id, &member.actions, my.abs() / m_rd_y.max(1e-18), &label, "Reduce the strong-axis moment", "Moment um die starke Achse senken", &[("mYK", my)]);
    push("en1999.6.2.5.m", "6.2.5", ("Bending resistance M_y,Rd", "Biegewiderstand M_y,Rd"), q_moment(my.abs()), q_moment(m_rd_y), format!("M_y,Ed = {:.2} kNm, elastic W = {:.0} mm³, M_y,Rd = {:.2} kNm", my / 1e3, w_y * 1e9, m_rd_y / 1e3), path("mYK"), rem);
    let rem = leaf_remedies("members", &member.id, &member.actions, mz.abs() / m_rd_z.max(1e-18), &label, "Reduce the weak-axis moment", "Moment um die schwache Achse senken", &[("mZK", mz)]);
    push("en1999.6.2.5.mz", "6.2.5", ("Bending resistance M_z,Rd", "Biegewiderstand M_z,Rd"), q_moment(mz.abs()), q_moment(m_rd_z), format!("M_z,Ed = {:.2} kNm, elastic W = {:.0} mm³, M_z,Rd = {:.2} kNm", mz / 1e3, w_z * 1e9, m_rd_z / 1e3), path("mZK"), Vec::new());
    let root3 = 3.0f64.sqrt();
    let shear = |area: f64, v: f64| shear_reduction(v, area * if has_haz || member.transverse_weld { alloy.rho_o_haz } else { 1.0 } * fo / (root3 * g1));
    let (rho_z, rho_y) = constants.map_or((0.0, 0.0), |k| (shear(k.a_vz, gov.v_z_ed), shear(k.a_vy, gov.v_y_ed)));
    let kept = 1.0 - rho_z.max(rho_y);
    let at = |x: f64, r: f64| if x == 0.0 { 0.0 } else { (x.abs() / (r * kept).max(1e-18)).min(1.0e6) };
    let u_nm = at(n_abs, n_rd) + at(my, m_rd_y) + at(mz, m_rd_z);
    let rem = leaf_remedies("members", &member.id, &member.actions, u_nm, &label, "Reduce the combined axial force and moments", "Normalkraft und Momente gemeinsam senken", &[("nK", n), ("mYK", my), ("mZK", mz)]);
    push("en1999.6.2.9.nm", "6.2.9", ("Combined axial force and bending", "Interaktion Normalkraft und Biegung"), q_dim(u_nm), q_dim(1.0), format!("N/N_Rd + M_y/M_y,Rd + M_z/M_z,Rd = {u_nm:.3}, f_o reduced to {:.0} % by the shear force", kept * 1e2), path("nK"), rem);
    let omega = |kc: f64, l: f64| if member.transverse_weld { part_1_1::omega_x(kc, alloy.rho_o_haz, member.transverse_weld_offset, l) } else { 1.0 };
    for (id, axis, i, len_field, l) in [("en1999.6.3.1.fb", "y", eff.iy, "bucklingLengthY", buckling_length(member, BucklingMode::Y)), ("en1999.6.3.1.fb.z", "z", eff.iz, "bucklingLengthZ", buckling_length(member, BucklingMode::Z))] {
        let lam = part_1_1::lambda_bar(l, i, eff.a, fo);
        let kc = part_1_1::chi_from_lambda(lam, alpha, lambda_0);
        let n_b = omega(kc, l) * kc * eff.a * fo / g1;
        let rem = leaf_remedies("members", &member.id, &member.actions, nc / n_b.max(1e-18), &label, &format!("Reduce the compression force (flexural buckling about {axis})"), &format!("Druckkraft senken (Biegeknicken um {axis})"), &[("nK", n.min(0.0))]);
        push(id, "6.3.1.1", if axis == "y" { ("Flexural buckling N_b,Rd,y", "Biegeknicken N_b,Rd,y") } else { ("Flexural buckling N_b,Rd,z", "Biegeknicken N_b,Rd,z") }, q_force(nc), q_force(n_b), format!("λ̄_{axis} = {lam:.4}, N_b,Rd,{axis} = {:.1} kN (A_eff = {:.1} mm², L_cr = {l:.2} m)", n_b / 1e3, eff.a * 1e6), format!("members[id={}].{len_field}", member.id), rem);
    }
    if let Some(k) = constants {
        let (checks, ltb) = free_shear_torsion_ltb(member, props, &shear_beside_welds(k, has_haz || member.transverse_weld, alloy.rho_o_haz), eff.class, m_rd_y, alloy, annex, params, gov, gaps, &rows);
        out.extend(checks);
        let n_b = |i: f64, l: f64| { let kc = part_1_1::chi_from_lambda(part_1_1::lambda_bar(l, i, eff.a, fo), alpha, lambda_0); omega(kc, l) * kc * eff.a * fo / g1 };
        let ((n_b_y, n_b_z), axis_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (n_b(eff.iy, buckling_length(member, BucklingMode::Y)), n_b(eff.iz, buckling_length(member, BucklingMode::Z))));
        let shared = SharedRows { flexural: [rows.flexural.as_slice(), axis_rows.as_slice()].concat(), lateral: ltb.rows, ..rows.clone() };
        let r = FreeResistances { class: eff.class, a_eff: eff.a, n_b_y, n_b_z, m_rd_y, m_rd_z, m_b_rd: ltb.m_b_rd, omega_lt: ltb.omega_lt };
        out.extend(free_stability(member, k, &r, alloy, annex, params, gov, gaps, &shared));
    }
    out
}
//#endregion 🔖️ComplianceHelpers
