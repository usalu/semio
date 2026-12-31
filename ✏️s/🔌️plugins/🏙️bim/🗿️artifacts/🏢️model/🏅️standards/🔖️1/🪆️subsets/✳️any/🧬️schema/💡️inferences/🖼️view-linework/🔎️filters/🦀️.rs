//! 🔎️ What a view lets through: the category of a drawn primitive or solid, the phase of an element, the primitives each detail level leaves out, and the crop of a plan. These are the
//! answers to "is this drawn in this view?"; the view's authored fields only parameterise them, nothing here is stored.

use crate::standards::v1::subsets::any::schema::inferences::plan_linework;
use semio_framework_geometry::{bulge::BulgeSeg, Point};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::SolidFamily;
use crate::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanLinework, PlanPolyline, PlanRegion, PlanStyle, PlanText, PlanVertex};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::view_linework::clip::{clip_ring, clip_segment, Rect};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{DetailLevel, Phase, ViewCategory};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, View};

/// 🧮️ The category a plan primitive of `kind` belongs to, none for the primitives of a vertical view that take the category of their element.
pub fn category_of_kind(kind: PlanKind) -> Option<ViewCategory> {
    use PlanKind::*;
    match kind {
        WallCut | WallLayer | WallOutline => Some(ViewCategory::Walls),
        CurtainAxis | CurtainMullion => Some(ViewCategory::CurtainWalls),
        WindowFrame | WindowGlazing | WindowSill | DoorLeaf | DoorSwing => Some(ViewCategory::Openings),
        ColumnCut | ColumnOutline => Some(ViewCategory::Columns),
        BeamOutline => Some(ViewCategory::Beams),
        SlabEdge | SlabHole => Some(ViewCategory::Slabs),
        RoofOutline => Some(ViewCategory::Roofs),
        StairOutline | StairRiser | StairCutLine | StairArrow | StairLanding => Some(ViewCategory::Stairs),
        RailingPath => Some(ViewCategory::Railings),
        SpaceOutline | SpaceTag => Some(ViewCategory::Spaces),
        GridLine | GridBubble | GridLabel => Some(ViewCategory::Grids),
        ViewMarker => Some(ViewCategory::Markers),
        SectionCut | Silhouette | Edge | Datum | DatumLabel => None,
        #[allow(unreachable_patterns)]
        _ => None,
    }
}

/// 🧮️ The category of the solids of a family, none for a family no category switches off yet.
pub fn category_of_family(family: SolidFamily) -> Option<ViewCategory> {
    match family {
        SolidFamily::Wall => Some(ViewCategory::Walls),
        SolidFamily::CurtainWall => Some(ViewCategory::CurtainWalls),
        SolidFamily::Window | SolidFamily::Door => Some(ViewCategory::Openings),
        SolidFamily::Column => Some(ViewCategory::Columns),
        SolidFamily::Beam => Some(ViewCategory::Beams),
        SolidFamily::Slab => Some(ViewCategory::Slabs),
        SolidFamily::Roof => Some(ViewCategory::Roofs),
        SolidFamily::Stair => Some(ViewCategory::Stairs),
        SolidFamily::Railing => Some(ViewCategory::Railings),
        #[allow(unreachable_patterns)]
        _ => None,
    }
}

/// 🕰️ The phase an element has, none for an id that is no element: the one rule of the `phase-visibility` inference (an element's own phase, its host's for an opening, new construction for a kind without a phase).
pub fn phase_of(snapshot: &ModelSnapshot, element: &str) -> Option<Phase> {
    semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::phase_of(snapshot, element)
}

/// 🕰️ The phases of every element on the storeys of a building, the one authored input the phase filter reads besides the view.
pub fn phases_of(snapshot: &ModelSnapshot, building: &str) -> std::collections::BTreeMap<String, Phase> {
    semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::phases_in(snapshot, building)
}

/// 🧮️ The category an element of the model belongs to, none for a kind no category switches off.
pub fn category_of_element(snapshot: &ModelSnapshot, id: &str) -> Option<ViewCategory> {
    use ViewCategory::*;
    [
        (snapshot.walls.contains_key(id), Walls),
        (snapshot.curtain_walls.contains_key(id), CurtainWalls),
        (snapshot.openings.contains_key(id), Openings),
        (snapshot.columns.contains_key(id), Columns),
        (snapshot.beams.contains_key(id), Beams),
        (snapshot.slabs.contains_key(id), Slabs),
        (snapshot.roofs.contains_key(id), Roofs),
        (snapshot.stairs.contains_key(id), Stairs),
        (snapshot.railings.contains_key(id), Railings),
        (snapshot.spaces.contains_key(id), Spaces),
        (snapshot.grids.contains_key(id), Grids),
    ]
    .into_iter()
    .find_map(|(held, category)| held.then_some(category))
}

/// 👁️ Whether the view's category and phase filters let `element` of `category` through: what its drawing and every selection rule of a window ask.
pub fn view_admits(snapshot: &ModelSnapshot, view: &View, element: &str, category: Option<ViewCategory>) -> bool {
    !category.is_some_and(|category| view.hides(category)) && !(view.phase.is_some() && phase_of(snapshot, element).is_some_and(|phase| !view.shows_phase(phase)))
}

/// 🔎️ Whether a plan primitive of an element survives the view's category, phase and detail filters.
pub fn lets_through(snapshot: &ModelSnapshot, view: &View, element: &str, kind: PlanKind, style: PlanStyle) -> bool {
    if !view_admits(snapshot, view, element, category_of_kind(kind)) {
        return false;
    }
    match view.detail {
        DetailLevel::Coarse => !(matches!(kind, PlanKind::WallLayer | PlanKind::WindowGlazing | PlanKind::WindowSill | PlanKind::DoorSwing | PlanKind::StairRiser | PlanKind::StairArrow | PlanKind::GridBubble) || style == PlanStyle::Hidden),
        DetailLevel::Medium | DetailLevel::Fine => true,
    }
}

fn spans(vertices: &[PlanVertex], closed: bool) -> Option<(f64, f64, f64, f64)> {
    let first = vertices.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.x, first.y, first.x, first.y);
    let mut from = first;
    for to in vertices[1..].iter().chain(closed.then_some(first)) {
        let (ax, ay, bx, by) = if from.bulge == 0.0 {
            (to.x, to.y, to.x, to.y)
        } else {
            let segment = BulgeSeg::new(Point::new(from.x, from.y), Point::new(to.x, to.y), from.bulge);
            let bounds = segment.bounds();
            (bounds.x0(), bounds.y0(), bounds.x1(), bounds.y1())
        };
        (x0, y0, x1, y1) = (x0.min(ax), y0.min(ay), x1.max(bx), y1.max(by));
        from = to;
    }
    Some((x0, y0, x1, y1))
}

/// ✂️ The plan primitives that touch the crop rectangle; a primitive is kept whole or dropped, never cut at the rectangle.
pub fn crop_plan(lines: PlanLinework, rect: &Rect) -> PlanLinework {
    let touches = |vertices: &[PlanVertex], closed| spans(vertices, closed).is_some_and(|(x0, y0, x1, y1)| rect.meets(x0, y0, x1, y1));
    PlanLinework {
        regions: lines.regions.into_iter().filter(|region: &PlanRegion| touches(&region.outer, true)).collect(),
        polylines: lines.polylines.into_iter().filter(|line: &PlanPolyline| touches(&line.vertices, line.closed)).collect(),
        texts: lines.texts.into_iter().filter(|text: &PlanText| rect.contains([text.x, text.y])).collect(),
        bounds: crate::standards::v1::subsets::any::schema::inferences::plan_linework::PlanBounds { min_x: rect.x0, min_y: rect.y0, max_x: rect.x1, max_y: rect.y1 },
        ..lines
    }
}

/// ✂️ The linework of a detail view: what the frame `rect` cuts is cut at the frame, so nothing is drawn outside it. A primitive with an arc stays whole when the frame meets it.
pub fn cut_plan(lines: PlanLinework, rect: &Rect) -> PlanLinework {
    let PlanLinework { regions, polylines, texts, bounds, cut_height, cut_elevation, storey } = crop_plan(lines, rect);
    let straight = |vertices: &[PlanVertex]| vertices.iter().all(|vertex| vertex.bulge == 0.0);
    let point = |vertex: &PlanVertex| [vertex.x, vertex.y];
    let vertex = |[x, y]: [f64; 2]| PlanVertex { x, y, bulge: 0.0 };
    let same = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= 1e-9 && (a[1] - b[1]).abs() <= 1e-9;
    let ring = |vertices: &[PlanVertex]| -> Vec<PlanVertex> {
        if straight(vertices) {
            clip_ring(&vertices.iter().map(point).collect::<Vec<_>>(), rect).into_iter().map(vertex).collect()
        } else {
            vertices.to_vec()
        }
    };
    let regions = regions
        .into_iter()
        .filter_map(|region| {
            let outer = ring(&region.outer);
            let holes = region.holes.iter().map(|hole| ring(hole)).filter(|hole| hole.len() >= 3).collect();
            (outer.len() >= 3).then(|| PlanRegion { outer, holes, ..region })
        })
        .collect();
    let polylines = polylines
        .into_iter()
        .flat_map(|line| {
            if !straight(&line.vertices) {
                return vec![line];
            }
            let count = line.vertices.len();
            let segments = if line.closed { count } else { count.saturating_sub(1) };
            let mut pieces: Vec<Vec<[f64; 2]>> = Vec::new();
            let mut whole = true;
            for index in 0..segments {
                let (a, b) = (point(&line.vertices[index]), point(&line.vertices[(index + 1) % count]));
                let Some((from, to)) = clip_segment(a, b, rect) else {
                    whole = false;
                    continue;
                };
                whole &= same(from, a) && same(to, b);
                match pieces.last_mut() {
                    Some(piece) if piece.last().is_some_and(|last| same(*last, from)) => piece.push(to),
                    _ => pieces.push(vec![from, to]),
                }
            }
            if whole {
                return vec![line];
            }
            pieces.into_iter().enumerate().map(|(index, piece)| PlanPolyline { id: format!("{}:{index}", line.id), closed: false, vertices: piece.into_iter().map(vertex).collect(), ..line.clone() }).collect()
        })
        .collect();
    PlanLinework { regions, polylines, texts, bounds, cut_height, cut_elevation, storey }
}
