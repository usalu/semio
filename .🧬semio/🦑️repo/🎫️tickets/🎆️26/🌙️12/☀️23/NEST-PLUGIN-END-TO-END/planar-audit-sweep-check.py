from pathlib import Path
import json
import shutil
import sqlite3
import subprocess
import sys

engine = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine")
verifier = engine / "◻️planar/✅️verify"
fixture = json.loads((verifier / "🧪️tests/🧫️fixtures/🔣️sheet-sweep.json").read_text())
cut_cases = json.loads((verifier / "🧪️tests/🧫️fixtures/guillotine-cursor.json").read_text())
conflict_cases = json.loads((verifier / "🧪️tests/🧫️fixtures/exact-conflicts.json").read_text())
individual = json.loads((verifier / "🧪️tests/🧫️fixtures/individual-obstacles.json").read_text())
flatten_cases = json.loads((verifier / "🧪️tests/🧫️fixtures/audit-flatten.json").read_text())
gap = fixture["gap"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table boxes(i integer, x0 real, y0 real, x1 real, y1 real)")
    db.executemany("insert into boxes values (?, ?, ?, ?, ?)", [(i, *bounds) for i, bounds in enumerate(fixture["bounds"])])
    broad = db.execute("""
        select a.i, b.i from boxes a join boxes b on a.i < b.i
        and a.x0 <= b.x1 + :gap and b.x0 <= a.x1 + :gap
        and a.y0 <= b.y1 + :gap and b.y0 <= a.y1 + :gap
        order by a.i, b.i
    """, {"gap": gap}).fetchall()
    assert [list(pair) for pair in broad] == fixture["pairs"], broad
    exact = db.execute("""
        with candidates as (
          select a.i a, b.i b,
            min(a.x1, b.x1) - max(a.x0, b.x0) as ox,
            min(a.y1, b.y1) - max(a.y0, b.y0) as oy
          from boxes a join boxes b on a.i < b.i
        )
        select a, b, case when ox > 0 and oy > 0 then 'Overlap' else 'Spacing' end
        from candidates
        where ox > 0 and oy > 0 or max(0, -ox)*max(0, -ox) + max(0, -oy)*max(0, -oy) < :squared
        order by a, b
    """, {"squared": (gap - 2e-8)**2}).fetchall()
    db.execute("create table cut_boxes(i integer, x0 real, y0 real, x1 real, y1 real)")
    def oracle_cuttable(boxes):
        if len(boxes) < 2:
            return True
        db.execute("delete from cut_boxes")
        db.executemany("insert into cut_boxes values (?, ?, ?, ?, ?)", [(i, *row) for i, row in enumerate(boxes)])
        for axis in (0, 1):
            low, high = ("x0", "x1") if axis == 0 else ("y0", "y1")
            for row in boxes:
                cut = row[axis + 2]
                before = [i for i, in db.execute(f"select i from cut_boxes where {high} <= ? order by i", (cut + 1e-6,))]
                after = [i for i, in db.execute(f"select i from cut_boxes where {low} >= ? order by i", (cut - 1e-6,))]
                if before and after and len(before) + len(after) == len(boxes):
                    return oracle_cuttable([boxes[i] for i in before]) and oracle_cuttable([boxes[i] for i in after])
        return False
    for case in cut_cases:
        assert oracle_cuttable(case["bounds"]) is case["cuttable"], case
    for case in conflict_cases:
        a, b, hole, clearance = case["outer"], case["other"], case["hole"], case["gap"]
        ox, oy, dx, dy = db.execute("select min(?, ?) - max(?, ?), min(?, ?) - max(?, ?), max(0, ? - ?, ? - ?), max(0, ? - ?, ? - ?)",
            (a[2], b[2], a[0], b[0], a[3], b[3], a[1], b[1], a[0], b[2], b[0], a[2], a[1], b[3], b[1], a[3])).fetchone()
        in_hole = bool(hole and db.execute("select ? >= ? and ? >= ? and ? <= ? and ? <= ?", (b[0], hole[0], b[1], hole[1], b[2], hole[2], b[3], hole[3])).fetchone()[0])
        distance = db.execute("select min(? - ?, ? - ?, ? - ?, ? - ?)", (b[0], hole[0], hole[2], b[2], b[1], hole[1], hole[3], b[3])).fetchone()[0] if in_hole else db.execute("select sqrt(? * ? + ? * ?)", (dx, dx, dy, dy)).fetchone()[0]
        result = "overlap" if ox > 0 and oy > 0 and not in_hole else "spacing" if clearance > 0 and distance < clearance - 2e-8 else "clear"
        assert result == case["result"], (case, result)
    def rectangle_relation(a, b):
        return db.execute("select min(?, ?) - max(?, ?), min(?, ?) - max(?, ?), max(0, ? - ?, ? - ?), max(0, ? - ?, ? - ?)",
            (a[2], b[2], a[0], b[0], a[3], b[3], a[1], b[1], a[0], b[2], b[0], a[2], a[1], b[3], b[1], a[3])).fetchone()
    for case in individual["cases"]:
        x, y = case["at"]
        shape = [x, y, x + individual["size"][0], y + individual["size"][1]]
        margin = case["margin"]
        inside = bool(db.execute("select ? >= 0 and ? >= 0 and ? <= 100 and ? <= 90 and (? <= 50 or ? <= 40)", (*shape, shape[2], shape[3])).fetchone()[0])
        border = individual["outline"]
        distances = []
        for a, b in zip(border, border[1:] + border[:1]):
            edge = [min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1])]
            _, _, dx, dy = rectangle_relation(shape, edge)
            distances.append(db.execute("select sqrt(? * ? + ? * ?)", (dx, dx, dy, dy)).fetchone()[0])
        outside = not inside or (margin > 0 and min(distances) < margin - 1e-4)
        def collides(box, gap):
            ox, oy, dx, dy = rectangle_relation(shape, box)
            distance, = db.execute("select sqrt(? * ? + ? * ?)", (dx, dx, dy, dy)).fetchone()
            return ox > 0 and oy > 0 or gap > 0 and distance < gap - 2e-8
        violations = (["outside"] if outside else []) + (["defect"] if collides(individual["hole"], margin) or collides(individual["defect"], 0) else []) + (["quality"] if collides(individual["zone"], 0) else [])
        assert violations == case["violations"], (case, violations)
    for case in flatten_cases:
        tolerance = case["tolerance"]
        if case["kind"] == "circle":
            count, = db.execute("select 2 * ceil(pi() * ? / sqrt(? / 10.0))", (case["radius"], tolerance)).fetchone()
        elif case["kind"] in ("quadratic", "cubic"):
            points = [case["start"]] + ([case["control"]] if case["kind"] == "quadratic" else [case["first"], case["second"]]) + [case["to"]]
            lengths = [db.execute("select sqrt(? * ? + ? * ?)", (b[0] - a[0], b[0] - a[0], b[1] - a[1], b[1] - a[1])).fetchone()[0] for a, b in zip(points, points[1:])]
            count, = db.execute("select 1 + ceil(? / sqrt(? / 10.0))", (sum(lengths), tolerance)).fetchone()
        else:
            points = case["points"]
            db.execute("create temp table flatten_points(i integer, x real, y real)")
            db.executemany("insert into flatten_points values (?, ?, ?)", [(i, *p) for i, p in enumerate(points)])
            count, = db.execute("select count(*) - 1 from (select i, x, y, lag(x) over (order by i) px, lag(y) over (order by i) py from flatten_points) where i = 0 or abs(x - px) > 1e-9 or abs(y - py) > 1e-9").fetchone()
            db.execute("drop table flatten_points")
        assert count == case["ringPoints"], (case, count)

def rust_array(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

boxes = ", ".join(map(rust_array, fixture["bounds"]))
pairs = ", ".join(f"({a}, {b})" for a, b in broad)
expected = ", ".join(f"({a}_u32, {b}_u32, ViolationKind::{kind})" for a, b, kind in exact)
cuts = ", ".join(f'(vec![{", ".join(f"AuditBounds {{ low: [{float(x0)}, {float(y0)}], high: [{float(x1)}, {float(y1)}] }}" for x0,y0,x1,y1 in case["bounds"])}], {str(case["cuttable"]).lower()})' for case in cut_cases)
conflicts = ", ".join(f'({rust_array(case["outer"])}, {"Some(" + rust_array(case["hole"]) + ")" if case["hole"] else "None"}, {rust_array(case["other"])}, {float(case["gap"])}, AuditConflictResult::{"Clear" if case["result"] == "clear" else "Conflict(ViolationKind::" + case["result"].title() + ")"})' for case in conflict_cases)
individual_cases = ", ".join(f'({rust_array(case["at"])}, {float(case["margin"])}, vec![{", ".join("ViolationKind::" + {"outside":"OutsideStock", "defect":"Defect", "quality":"QualityZone"}[kind] for kind in case["violations"])}])' for case in individual["cases"])
outline = ", ".join(rust_array(point) for point in individual["outline"])
def contour_rust(case):
    if case["kind"] == "lines": return "Contour::polygon(&[" + ", ".join(rust_array(p) for p in case["points"]) + "])"
    if case["kind"] == "circle": return f'Contour::circle([0.0, 0.0], {float(case["radius"])})'
    edge = f'Edge::Quadratic {{ control: {rust_array(case["control"])}, to: {rust_array(case["to"])} }}' if case["kind"] == "quadratic" else f'Edge::Cubic {{ first: {rust_array(case["first"])}, second: {rust_array(case["second"])}, to: {rust_array(case["to"])} }}'
    return f'Contour {{ start: {rust_array(case["start"])}, edges: vec![{edge}] }}'
flatten_vectors = ", ".join(f'({contour_rust(case)}, {float(case["tolerance"])}, {case["ringPoints"]})' for case in flatten_cases)
source = f"""
use semio_s_plugin_nest_planar::*;
use semio_s_plugin_nest_geometry::audit::{{AuditBorderTraversal, AuditFlattenCursor, crosses, distance_to_segment, edges, inside}};
use semio_s_plugin_nest_foundation::trig;
use std::sync::Arc;
use std::time::Instant;

fn previous_border(region: &AuditRegion, border: &[Vec<[f64; 2]>], margin: f64) -> bool {{
    edges(region.rings()).any(|(a,b)| edges(border).any(|(c,d)| crosses(a,b,c,d)))
        || region.probes().iter().any(|&p| !inside(border,p) && edges(border).all(|(a,b)| distance_to_segment(p,a,b) > 1e-4))
        || (margin > 0.0 && edges(region.rings()).any(|(a,b)| edges(border).any(|(c,d)| distance_to_segment(a,c,d).min(distance_to_segment(c,a,b)) < margin - 1e-4)))
}}

fn previous_flatten(contour: &Contour, tolerance: f64) -> Vec<[f64; 2]> {{
    let fine = tolerance / 10.0;
    let mut ring = vec![contour.start];
    let mut from = contour.start;
    let pieces = |length: f64| ((length / fine.sqrt()).ceil() as usize).clamp(8, 2048);
    for edge in &contour.edges {{
        match *edge {{
            Edge::Line {{ to }} => ring.push(to),
            Edge::Arc {{ to, bulge }} if bulge != 0.0 => {{
                let chord = [to[0] - from[0], to[1] - from[1]];
                let length = chord[0].hypot(chord[1]);
                let half = 2.0 * trig::atan2(bulge, 1.0);
                let (sine, cosine) = trig::sin_cos(half);
                let radius = length / (2.0 * sine);
                let centre = [(from[0] + to[0]) * 0.5 - chord[1] / length * radius * cosine, (from[1] + to[1]) * 0.5 + chord[0] / length * radius * cosine];
                let count = pieces((radius * half).abs() * 2.0);
                for i in 1..count {{
                    let (s, c) = trig::sin_cos(2.0 * half * i as f64 / count as f64);
                    let spoke = [from[0] - centre[0], from[1] - centre[1]];
                    ring.push([centre[0] + spoke[0] * c - spoke[1] * s, centre[1] + spoke[0] * s + spoke[1] * c]);
                }}
                ring.push(to);
            }}
            Edge::Arc {{ to, .. }} => ring.push(to),
            Edge::Quadratic {{ control, to }} => {{
                let count = pieces((control[0] - from[0]).hypot(control[1] - from[1]) + (to[0] - control[0]).hypot(to[1] - control[1]));
                for i in 1..=count {{ let t = i as f64 / count as f64; ring.push([0,1].map(|k| (1.0 - t) * ((1.0 - t) * from[k] + t * control[k]) + t * ((1.0 - t) * control[k] + t * to[k]))); }}
            }}
            Edge::Cubic {{ first, second, to }} => {{
                let count = pieces((first[0] - from[0]).hypot(first[1] - from[1]) + (second[0] - first[0]).hypot(second[1] - first[1]) + (to[0] - second[0]).hypot(to[1] - second[1]));
                for i in 1..=count {{ let t = i as f64 / count as f64; let u = 1.0 - t; ring.push([0,1].map(|k| u*u*u*from[k] + 3.0*u*u*t*first[k] + 3.0*u*t*t*second[k] + t*t*t*to[k])); }}
            }}
        }}
        from = edge.to();
    }}
    ring.dedup_by(|a,b| (a[0]-b[0]).abs() <= 1e-9 && (a[1]-b[1]).abs() <= 1e-9);
    if ring.len() > 1 && (ring[0][0]-ring[ring.len()-1][0]).abs() <= 1e-9 && (ring[0][1]-ring[ring.len()-1][1]).abs() <= 1e-9 {{ ring.pop(); }}
    ring
}}

mod sweep {{
    use semio_s_plugin_nest_planar::{{AuditBounds, AuditSweepCursor}};
    fn legacy(boxes: &[AuditBounds], gap: f64) -> Vec<(usize, usize)> {{
        let spread = |axis: usize| {{
            let (low, high, width) = boxes.iter().fold((f64::INFINITY, f64::NEG_INFINITY, 0.0_f64), |(low, high, width), row| (low.min(row.low[axis]), high.max(row.high[axis]), width.max(row.high[axis] - row.low[axis])));
            (high - low) / (width + gap).max(2e-8)
        }};
        let axis = usize::from(spread(1) > spread(0));
        let mut order: Vec<_> = (0..boxes.len()).collect();
        order.sort_unstable_by(|&a, &b| boxes[a].low[axis].total_cmp(&boxes[b].low[axis]));
        let mut active = Vec::new();
        let mut pairs = Vec::new();
        for index in order {{
            active.retain(|&other: &usize| boxes[index].low[axis] <= boxes[other].high[axis] + gap);
            for &other in &active {{
                if (0..2).all(|a| boxes[index].low[a] <= boxes[other].high[a] + gap && boxes[other].low[a] <= boxes[index].high[a] + gap) {{ pairs.push((other, index)); }}
            }}
            active.push(index);
        }}
        pairs
    }}
    pub fn check(boxes: &[[f64; 4]], gap: f64) -> Vec<(usize, usize)> {{
        let boxes: Vec<_> = boxes.iter().map(|&[x0,y0,x1,y1]| AuditBounds {{ low:[x0,y0], high:[x1,y1] }}).collect();
        let expected = legacy(&boxes, gap);
        for cut in [0, 1, 7, 40] {{
            let mut cursor = AuditSweepCursor::new(boxes.clone(), gap);
            for _ in 0..cut {{ if cursor.advance(1, |_,_| {{}}).1 {{ break; }} }}
            let mut retirement = cursor.into_retirement();
            let (_, empty) = retirement.advance(0);
            if !boxes.is_empty() {{ assert!(!empty); }}
            loop {{ let (spent, done) = retirement.advance(3); assert!(spent <= 3); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(retirement.advance(1), (0, true));
        }}
        for budget in [1, 2, 7, usize::MAX] {{
            let mut cursor = AuditSweepCursor::new(boxes.clone(), gap);
            if !boxes.is_empty() {{ assert_eq!(cursor.advance(0, |_,_| panic!("zero budget")), (0, false)); }}
            let mut actual = Vec::new();
            loop {{
                let (spent, done) = cursor.advance(budget, |a,b| actual.push((a,b)));
                assert!(spent <= budget);
                if done {{ break; }}
                assert!(spent > 0);
            }}
            assert_eq!(actual, expected);
            assert_eq!(cursor.advance(1, |_,_| panic!("completed")), (0, true));
        }}
        let mut pairs: Vec<_> = expected.into_iter().map(|(a,b)| (a.min(b),a.max(b))).collect();
        pairs.sort_unstable(); pairs
    }}
}}
fn placements(boxes: &[[f64; 4]]) -> (Vec<PlanarPart>, Vec<PlanarPlacement>) {{
    let mut parts = Vec::new();
    let mut layout = Vec::new();
    for (i,&[x0,y0,x1,y1]) in boxes.iter().enumerate() {{
        parts.push(PlanarPart {{ outline:Contour::rectangle(x1-x0,y1-y0),quantity:1,..Default::default() }});
        layout.push(PlanarPlacement {{ instance:InstanceId::new(i as u32,0),stock:StockId::new(0,0),pose:PlanarPose{{x:x0+10.,y:y0+10.,..Default::default()}},hold:Hold::Free }});
    }}
    (parts,layout)
}}
fn main() {{
    let simple = PlanarProblem {{ parts: vec![PlanarPart {{ outline: Contour::rectangle(5.0,5.0), ..Default::default() }}], stock: vec![PlanarStock::rectangle(20.0,20.0)], rules: PlanarRules {{ guillotine: true, ..Default::default() }} }};
    let placement = PlanarPlacement {{ instance: InstanceId::new(0,0), stock: StockId::new(0,0), pose: PlanarPose::default(), hold: Hold::Free }};
    let audit = Arc::new(Auditor::new(&simple));
    let mut preparation = audit.prepare_owned_check(std::iter::once(placement));
    while !preparation.advance(16).1 {{}}
    let mut pairs = preparation.into_prepared().ok().unwrap().into_pairs();
    assert_eq!(pairs.advance(7), (7, false));
    let mut retirement = pairs.into_retirement();
    assert_eq!(retirement.advance_cursors(0), (0, false));
    let mut units = 0;
    loop {{ let (spent, done) = retirement.advance_cursors(1); units += spent; if done {{ break; }} assert!(spent > 0); }}
    assert!(units >= 5);
    while !retirement.advance_seats(1).1 {{}}
    for (contour, tolerance, count) in [{flatten_vectors}] {{
        let expected = previous_flatten(&contour, tolerance);
        assert_eq!(expected.len(), count);
        for budget in [1, 2, 7, usize::MAX] {{
            let mut cursor = AuditFlattenCursor::new(contour.start, tolerance);
            assert_eq!(cursor.advance(&contour, 0), (0, false));
            cursor = match cursor.into_ring() {{ Err(cursor) => cursor, Ok(_) => panic!("unfinished contour") }};
            loop {{ let (spent, done) = cursor.advance(&contour, budget); assert!(spent <= budget); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(cursor.advance(&contour, 1), (0, true));
            assert_eq!(cursor.into_ring().ok().unwrap(), expected);
        }}
    }}
    let mut curve_seed = 19_u64;
    for i in 0..100 {{
        let mut next = || {{ curve_seed = curve_seed.wrapping_mul(6364136223846793005).wrapping_add(1); (curve_seed >> 32) as f64 / u32::MAX as f64 }};
        let a = next() * 5.0 + 1.0; let b = next() * 8.0 + 1.0; let c = next() * 5.0 + 1.0;
        let bulge = if i % 4 == 0 {{ -0.0 }} else if i % 2 == 0 {{ -0.25 - next() }} else {{ 0.25 + next() }};
        let contour = Contour {{ start: [0.0,0.0], edges: vec![Edge::Arc {{ to: [a,b], bulge }}, Edge::Quadratic {{ control: [a+c,b+3.0], to: [a+2.0*c,0.0] }}, Edge::Cubic {{ first: [a+c,-b], second: [c,-b], to: [0.0,0.0] }}] }};
        let expected = previous_flatten(&contour, 0.25);
        for budget in [1, 7] {{
            let mut cursor = AuditFlattenCursor::new(contour.start, 0.25);
            while !cursor.advance(&contour, budget).1 {{}}
            assert_eq!(cursor.into_ring().ok().unwrap(), expected);
        }}
    }}
    for part_in_hole in [true, false] {{
        let part = PlanarPart {{ outline: Contour::circle([0.0,0.0],5.0), holes: vec![Contour::circle([0.0,0.0],1.0)], ..Default::default() }};
        let curved = PlanarPart {{ outline: Contour {{ start: [0.0,0.0], edges: vec![Edge::Quadratic {{ control: [5.0,10.0], to: [10.0,0.0] }}] }}, ..Default::default() }};
        let stock = PlanarStock {{ outline: Contour::rectangle(100.0,100.0), holes: vec![Contour::circle([30.0,30.0],2.0)], defects: vec![Contour::rectangle(3.0,3.0)], zones: vec![Zone {{ contour: Contour::circle([70.0,70.0],3.0), grade: 1 }}], ..Default::default() }};
        let problem = PlanarProblem {{ parts: vec![part, curved], stock: vec![stock], rules: PlanarRules {{ part_in_hole, ..Default::default() }} }};
        let placements = [PlanarPlacement {{ instance: InstanceId::new(0,0), stock: StockId::new(0,0), pose: PlanarPose {{ x:30.0, y:30.0, ..Default::default() }}, hold: Hold::Free }}, PlanarPlacement {{ instance: InstanceId::new(1,0), stock: StockId::new(0,0), pose: PlanarPose {{ x:50.0, y:20.0, ..Default::default() }}, hold: Hold::Free }}];
        let expected = verify(&problem, &placements);
        assert!(expected.iter().any(|v| v.kind == ViolationKind::Defect));
        for budget in [1, 7, usize::MAX] {{
            let mut builder = AuditorPreparation::new(problem.clone());
            assert_eq!(builder.advance(0), (0, false));
            let mut units = 0;
            loop {{ let (spent, done) = builder.advance(budget); assert!(spent <= budget); units += spent; if done {{ break; }} assert!(spent > 0); }}
            assert!(units > 100);
            let audit = builder.into_auditor().ok().unwrap();
            assert_eq!(audit.check(&placements), expected);
        }}
        for cut in [0, 1, 7, 100, 1000, 5000] {{
            let mut builder = AuditorPreparation::new(problem.clone());
            for _ in 0..cut {{ if builder.advance(1).1 {{ break; }} }}
            let mut retirement = builder.into_retirement();
            let (_, empty) = retirement.advance_geometry(0);
            if cut == 0 {{ assert!(empty); }}
            loop {{ let (spent, done) = retirement.advance_geometry(3); assert!(spent <= 3); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(retirement.advance_geometry(1), (0, true));
        }}
    }}
    let ring = |[x0,y0,x1,y1]: [f64; 4]| vec![[x0,y0], [x1,y0], [x1,y1], [x0,y1]];
    let outline = vec![{outline}];
    let mut random = 7_u64;
    for case in 0..500 {{
        let mut next = || {{ random = random.wrapping_mul(6364136223846793005).wrapping_add(1); (random >> 32) as f64 / u32::MAX as f64 }};
        let x = next() * 130.0 - 15.0; let y = next() * 120.0 - 15.0;
        let width = 3.0 + next() * 20.0; let height = 3.0 + next() * 20.0;
        let mut rings = vec![ring([x, y, x + width, y + height])];
        if case % 5 == 0 {{ rings.push(ring([x + width * 0.3, y + height * 0.3, x + width * 0.7, y + height * 0.7])); }}
        let region = AuditRegion::new(rings);
        for margin in [0.0, 2.0] {{
            let expected = previous_border(&region, std::slice::from_ref(&outline), margin);
            for budget in [1, 7, usize::MAX] {{
                let mut cursor = AuditBorderTraversal::new(margin, 1e-4);
                assert_eq!(cursor.advance(&region, &outline, 0), (0, None));
                loop {{
                    let (spent, result) = cursor.advance(&region, &outline, budget);
                    assert!(spent <= budget);
                    if let Some(result) = result {{ assert_eq!(result, expected); break; }}
                    assert!(spent > 0);
                }}
            }}
        }}
    }}
    for (at, margin, expected) in [{individual_cases}] {{
        let part = PlanarPart {{ outline: Contour::rectangle(5.0,5.0), minimum_grade: Some(2), ..Default::default() }};
        let stock = PlanarStock {{ outline: Contour::polygon(&[{outline}]), holes: vec![Contour::polygon(&ring({rust_array(individual["hole"])}))], defects: vec![Contour::polygon(&ring({rust_array(individual["defect"])}))], zones: vec![Zone {{ contour: Contour::polygon(&ring({rust_array(individual["zone"])})), grade: 1 }}], margins: Margins {{ left: margin, right: margin, bottom: margin, top: margin }}, ..Default::default() }};
        let problem = PlanarProblem {{ parts: vec![part], stock: vec![stock], rules: PlanarRules::default() }};
        let placement = PlanarPlacement {{ instance: InstanceId::new(0,0), stock: StockId::new(0,0), pose: PlanarPose {{ x: at[0], y: at[1], ..Default::default() }}, hold: Hold::Free }};
        let batch = verify(&problem, &[placement]);
        assert_eq!(batch.iter().map(|v| v.kind).collect::<Vec<_>>(), expected);
        let mut build = AuditorPreparation::new(problem.clone());
        assert_eq!(build.advance(0), (0, false));
        build = match build.into_auditor() {{ Err(build) => build, Ok(_) => panic!("unfinished auditor") }};
        loop {{ let (spent, done) = build.advance(1); assert!(spent <= 1); if done {{ break; }} assert!(spent > 0); }}
        assert_eq!(build.advance(1), (0, true));
        let built = build.into_auditor().ok().unwrap();
        assert_eq!(built.check(&[placement]), batch);
        let mut auditor = Auditor::new(&problem);
        for budget in [1, 2, 7, usize::MAX] {{
            let mut retained = auditor.prepare_check(std::iter::once(placement));
            assert_eq!(retained.advance(0), (0, false));
            let mut units = 0;
            loop {{
                let (spent, done) = retained.advance(budget);
                assert!(spent <= budget); units += spent;
                if done {{ break; }}
                assert!(spent > 0);
            }}
            assert!(units > 1);
            assert_eq!(retained.processed(), 1);
            let mut pairs = retained.into_prepared().ok().unwrap().into_pairs();
            while !pairs.advance(budget).1 {{}}
            assert_eq!(pairs.into_violations().ok().unwrap(), batch);
        }}
        assert_eq!(auditor.audit(&[placement]).contains(&placement.instance), !expected.is_empty());
    }}
    for (outer, hole, other, gap, expected) in [{conflicts}] {{
        let mut rings = vec![ring(outer)];
        if let Some(hole) = hole {{ rings.push(ring(hole)); }}
        let first = AuditRegion::new(rings.clone());
        let second = AuditRegion::new(vec![ring(other)]);
        for (a, b) in [(&first, &second), (&second, &first)] {{
            for budget in [1, 2, 7, usize::MAX] {{
                let mut cursor = a.conflict_cursor(b, gap);
                assert_eq!(cursor.advance(0), (0, AuditConflictResult::Pending));
                loop {{
                    let (spent, result) = cursor.advance(budget);
                    assert!(spent <= budget);
                    if result != AuditConflictResult::Pending {{ assert_eq!(result, expected); break; }}
                    assert!(spent > 0);
                }}
                assert_eq!(cursor.advance(1), (0, expected));
            }}
        }}
        let part = PlanarPart {{ outline: Contour::polygon(&rings[0]), holes: rings[1..].iter().map(|r| Contour::polygon(r)).collect(), ..Default::default() }};
        let other_part = PlanarPart {{ outline: Contour::polygon(&ring(other)), ..Default::default() }};
        let problem = PlanarProblem {{ parts: vec![part, other_part], stock: vec![PlanarStock::rectangle(100.0,100.0)], rules: PlanarRules {{ spacing: gap, ..Default::default() }} }};
        let layout = [0,1].map(|part| PlanarPlacement {{ instance: InstanceId::new(part,0), stock: StockId::new(0,0), pose: PlanarPose {{ x: 20.0, y: 20.0, ..Default::default() }}, hold: Hold::Free }});
        let results = verify(&problem, &layout);
        let actual = results.iter().find(|v| matches!(v.kind, ViolationKind::Overlap | ViolationKind::Spacing)).map_or(AuditConflictResult::Clear, |v| AuditConflictResult::Conflict(v.kind));
        assert_eq!(actual, expected);
    }}
    for (bounds, expected) in [{cuts}] {{
        for cut in [0, 1, 7, 40] {{
            let mut cursor = AuditGuillotineCursor::new(bounds.clone());
            for _ in 0..cut {{ if cursor.advance(1).1.is_some() {{ break; }} }}
            let mut retirement = cursor.into_retirement();
            loop {{ let (spent, done) = retirement.advance(2); assert!(spent <= 2); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(retirement.advance(1), (0, true));
        }}
        for budget in [1, 2, 7, usize::MAX] {{
            let mut cursor = AuditGuillotineCursor::new(bounds.clone());
            assert_eq!(cursor.advance(0), (0, None));
            loop {{
                let (spent, result) = cursor.advance(budget);
                assert!(spent <= budget);
                if let Some(result) = result {{ assert_eq!(result, expected); break; }}
                assert!(spent > 0);
            }}
            assert_eq!(cursor.advance(1), (0, Some(expected)));
        }}
    }}
    let boxes = [{boxes}];
    assert_eq!(sweep::check(&boxes,{float(gap)}),vec![{pairs}]);
    for transposed in [false,true] {{
        let boxes = boxes.map(|[x0,y0,x1,y1]| if transposed {{ [y0,x0,y1,x1] }} else {{ [x0,y0,x1,y1] }});
        assert_eq!(sweep::check(&boxes,{float(gap)}),vec![{pairs}]);
        let (parts,mut layout) = placements(&boxes);
        let mut sheet = PlanarStock::rectangle(500.,500.);
        sheet.quantity = Some(2);
        let problem = PlanarProblem {{ parts,stock:vec![sheet],rules:PlanarRules {{ spacing:{float(gap)},..Default::default() }} }};
        let mut found:Vec<_> = verify(&problem,&layout).into_iter().map(|v| (v.instances[0].part,v.instances[1].part,v.kind)).collect();
        found.sort_unstable();
        assert_eq!(found,vec![{expected}]);
        let auditor = Auditor::new(&problem);
        let mut cases = layout.clone();
        cases.push(layout[0]);
        let mut unknown = layout[0]; unknown.instance = InstanceId::new(999, 0); cases.push(unknown);
        let mut wrong_stock = layout[1]; wrong_stock.stock = StockId::new(999, 0); cases.push(wrong_stock);
        let batch = auditor.check(&cases);
        assert!(batch.iter().any(|v| v.kind == ViolationKind::Duplicate));
        assert!(batch.iter().any(|v| v.kind == ViolationKind::UnknownInstance));
        assert!(batch.iter().any(|v| v.kind == ViolationKind::UnknownStock));
        for budget in [1, 2, 7, usize::MAX] {{
            let mut retained = auditor.prepare_check(cases.iter().copied());
            assert_eq!(retained.advance(0), (0, false));
            retained = match retained.into_prepared() {{ Err(retained) => retained, Ok(_) => panic!("unfinished check handed off") }};
            loop {{
                let before = retained.processed();
                let (spent, done) = retained.advance(budget);
                assert!(spent <= budget);
                assert!(retained.processed() - before <= spent);
                if done {{ break; }}
                assert!(spent > 0);
            }}
            assert_eq!(retained.processed(), cases.len());
            assert!(retained.violations().iter().any(|v| v.kind == ViolationKind::Duplicate));
            let mut pairs = retained.into_prepared().ok().unwrap().into_pairs();
            assert_eq!(pairs.advance(0), (0, false));
            assert!(pairs.take_violations().is_none());
            pairs = match pairs.into_violations() {{ Err(pairs) => pairs, Ok(_) => panic!("unfinished pairs handed off") }};
            loop {{
                let (spent, done) = pairs.advance(budget);
                assert!(spent <= budget);
                if done {{ break; }}
                assert!(spent > 0);
            }}
            assert_eq!(pairs.advance(1), (0, true));
            assert_eq!(pairs.take_violations().unwrap(), batch);
            assert!(pairs.take_violations().is_none());
            let mut retirement = pairs.into_retirement();
            assert_eq!(retirement.advance_seats(0), (0, false));
            loop {{ let (spent, done) = retirement.advance_seats(budget); assert!(spent <= budget); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(retirement.advance_seats(1), (0, true));
        }}
        for cut in [0, 1, 7, 40, 100, 1000] {{
            let audit = Arc::new(Auditor::new(&problem));
            let weak = Arc::downgrade(&audit);
            let mut preparing = audit.clone().prepare_owned_check(cases.clone().into_iter());
            drop(audit);
            for _ in 0..cut {{ if preparing.advance(1).1 {{ break; }} }}
            let mut retirement = preparing.into_retirement();
            loop {{ let (spent, done) = retirement.advance_seats(2); assert!(spent <= 2); if done {{ break; }} assert!(spent > 0); }}
            assert!(weak.upgrade().is_some());
            drop(retirement);
            assert!(weak.upgrade().is_none());
        }}
        for cut in [0, 1, 7, 40, 100, 1000] {{
            let audit = Arc::new(Auditor::new(&problem));
            let weak = Arc::downgrade(&audit);
            let mut preparing = audit.clone().prepare_owned_check(cases.clone().into_iter());
            drop(audit);
            while !preparing.advance(16).1 {{}}
            let mut pairs = preparing.into_prepared().ok().unwrap().into_pairs();
            for _ in 0..cut {{ if pairs.advance(1).1 {{ break; }} }}
            let mut retirement = pairs.into_retirement();
            loop {{ let (spent, done) = retirement.advance_cursors(2); assert!(spent <= 2); if done {{ break; }} assert!(spent > 0); }}
            assert_eq!(retirement.advance_cursors(1), (0, true));
            loop {{ let (spent, done) = retirement.advance_seats(3); assert!(spent <= 3); if done {{ break; }} assert!(spent > 0); }}
            assert!(weak.upgrade().is_some());
            drop(retirement);
            assert!(weak.upgrade().is_none());
        }}
        let audit = Arc::new(Auditor::new(&problem));
        let weak = Arc::downgrade(&audit);
        let mut preparing = audit.clone().prepare_owned_check(cases.clone().into_iter());
        drop(audit);
        while !preparing.advance(16).1 {{}}
        let mut retirement = preparing.into_prepared().ok().unwrap().into_retirement();
        while !retirement.advance_seats(3).1 {{}}
        assert!(weak.upgrade().is_some());
        drop(retirement);
        assert!(weak.upgrade().is_none());
        let mut empty = auditor.prepare_check(std::iter::empty());
        assert_eq!(empty.advance(0), (0, false));
        assert_eq!(empty.advance(1), (0, true));
        assert!(empty.into_prepared().ok().unwrap().finish().is_empty());
        layout[0].stock=StockId::new(0,1);
        assert!(verify(&problem,&layout).iter().all(|v| !v.instances.contains(&InstanceId::new(0,0))));
        let mut grouped = problem.clone();
        grouped.parts[0].group = Some(7);
        grouped.parts[1].group = Some(7);
        grouped.rules.guillotine = true;
        let audit = Auditor::new(&grouped);
        let expected = audit.check(&layout);
        assert!(expected.iter().any(|v| v.kind == ViolationKind::Group));
        assert!(expected.iter().any(|v| v.kind == ViolationKind::Guillotine));
        let mut preparation = audit.prepare_check(layout.iter().copied());
        while !preparation.advance(2).1 {{}}
        let mut pairs = preparation.into_prepared().ok().unwrap().into_pairs();
        while !pairs.advance(1).1 {{}}
        assert_eq!(pairs.into_violations().ok().unwrap(), expected);
    }}
    if std::env::args().any(|arg| arg == "--quick") {{ return; }}
    let count=10000;
    let problem=PlanarProblem {{
        parts:vec![PlanarPart {{ outline:Contour::rectangle(10.,10.),quantity:count,..Default::default() }}],
        stock:vec![PlanarStock::rectangle(120_000.,100.)],
        rules:PlanarRules {{ spacing:1.,..Default::default() }},
    }};
    let layout:Vec<_> = (0..count).map(|copy| PlanarPlacement {{
        instance:InstanceId::new(0,copy),stock:StockId::new(0,0),pose:PlanarPose{{x:f64::from(copy)*12.,..Default::default()}},hold:Hold::Free,
    }}).collect();
    let start=Instant::now();
    assert!(verify(&problem,&layout).is_empty());
    println!("Actual planar verifier checked {{count}} placements on one sheet in {{:?}}.",start.elapsed());
}}
"""
output = Path(__file__).parent / "🗑️generated/planar-audit"
output.mkdir(parents=True, exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
prefix = "semio_s_plugin_nest_"
libraries = {}
def rustc(*arguments):
    optimization = [] if "--quick" in sys.argv else ["-O"]
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", *optimization, "-L", str(output), *map(str, arguments)], check=True)
try:
    for crate, input_path, dependencies in [
        ("foundation", engine/"🏛️foundation/🦀️.rs", ()),
        ("geometry", engine/"🔷️geometry/🦀️.rs", ("foundation",)),
        ("planar", engine/"◻️planar/🦀️.rs", ("foundation","geometry")),
    ]:
        library = output / f"lib{prefix}{crate}.rlib"
        rustc("--crate-name", prefix+crate, "--crate-type", "rlib", input_path, "-o", library,
              *(value for dep in dependencies for value in ("--extern", f"{prefix}{dep}={libraries[dep]}")))
        libraries[crate] = library
    runner = output / "check.rs"
    binary = output / "check"
    runner.write_text(source)
    rustc(runner, "-o", binary, "--extern", f"{prefix}planar={libraries['planar']}", "--extern", f"{prefix}geometry={libraries['geometry']}", "--extern", f"{prefix}foundation={libraries['foundation']}")
    subprocess.run([str(binary), *sys.argv[1:]], check=True)
finally:
    shutil.rmtree(output)
print("Actual planar verify and broad sweep matched the independent SQLite rectangle comparisons.")
