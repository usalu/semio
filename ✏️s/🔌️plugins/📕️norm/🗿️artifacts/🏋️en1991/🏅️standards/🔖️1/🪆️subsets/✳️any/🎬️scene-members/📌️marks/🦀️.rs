//! 📌️ Marks: a document row whose entries give no geometry (an unknown vehicle designation, a length of 0, a design case without a chosen design check) still stands in the scene as a plate toned by its checks, so its entry error can be seen, selected and corrected.

use super::members::kit::*;
use super::members::layout::{Layout, Pose};
use super::members::{handles, Ctx};
use super::scene::projection::Part;
use super::scene::*;
use std::collections::BTreeSet;

const START: [f64; 2] = [-4.0, -3.0];
const SIDE: f64 = 1.0;
const STEP: f64 = 1.5;
const SLOTS: usize = 12;
const LIFT: f64 = 0.1;

/// 📍️ The pose of the structure a collection belongs to; every row of the collection declares that structure as a dependency, a design case stamps the building instead.
fn home<'a>(layout: &'a Layout, collection: &str) -> &'a Pose {
    match collection {
        "bridgeLanes" | "specialVehicles" | "windBridges" | "thermalSections" | "footbridges" | "railDynamics" | "loadDispersals" | "fatigueModels" | "supportCollisions" | "railDerailments" | "railLoadGroups" => &layout.bridge,
        "bulkSolids" | "rotatingMachines" | "dustExplosions" => &layout.silo,
        "craneHoists" => &layout.crane,
        "selfWeightElements" => &layout.self_weight,
        _ => &layout.building,
    }
}

/// 📌️ One plate per row of `part` that owns an applicable check and that no other module has drawn. Its place depends on the id alone, so an edit of another row leaves the fragment in the cache.
pub fn project(ctx: &Ctx<'_>, part: Part<'_>, out: &mut Out) {
    let (d, layout) = (ctx.input.document, ctx.layout);
    let mut drawn: BTreeSet<String> = out.entities.iter().map(|e| base_id(&e.entity.id).to_owned()).collect();
    let ids: Vec<String> = match part {
        Part::All => entities_of(d).into_iter().map(|e| e.id).collect(),
        Part::Entity(id) => vec![id.to_owned()],
        Part::Global => Vec::new(),
    };
    for id in ids {
        if id.is_empty() || global::ALL.contains(&id.as_str()) || !drawn.insert(id.clone()) {
            continue;
        }
        let Some(kind) = entity_kind_of(d, &id) else { continue };
        let Some(bound) = ctx.binding(&id, &[]).filter(|bound| bound.status != CheckStatus::NotApplicable) else { continue };
        if !out.own(&id) {
            continue;
        }
        let slot = id.bytes().map(usize::from).sum::<usize>() % SLOTS;
        let (x, y) = (START[0], START[1] - STEP * slot as f64);
        let points: Vec<Vec3> = rect2(x, y - SIDE, x + SIDE, y).iter().map(|p| home(layout, kind.collection).at(p[0], p[1], LIFT)).collect();
        let name = bi(|de| format!("{} {id}", if de { kind.label_de } else { kind.label_en }));
        let detail = bi(|de| if de { format!("{} {id}: mit diesen Eingaben nicht darstellbar, siehe Nachweise", kind.label_de) } else { format!("{} {id}: cannot be drawn with these entries, see its checks", kind.label_en) });
        let tone = tone_of(&Some(bound.clone()));
        out.push(
            Spec::new(EntityKind::Surface, id.clone(), kind.collection, Geometry::Surface(SurfaceGeometry { shape: SurfaceShape::Polygon { polygon: polygon3(&points) } }), MaterialRole::Neutral, name.clone(), LAYER_ANNOTATIONS)
                .bound(Some(bound))
                .detail(detail)
                .handles(handles::ids(d, layout, &id)),
            &points,
        );
        out.label(format!("{id}:label"), centroid(&points), name, tone);
    }
}
