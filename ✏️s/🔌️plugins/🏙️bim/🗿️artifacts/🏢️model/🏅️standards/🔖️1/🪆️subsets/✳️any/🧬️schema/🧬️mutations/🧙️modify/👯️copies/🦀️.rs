//! 👯️ The copies and the in-place images of the modify kernel. A copy is a set of created records: the image of every source element under
//! a map, the openings of a copied wall or curtain wall hosted on its copy, the panel overrides of a copied curtain wall, the sweeps of a copied wall hosted on its copy, and the property and classification entries of every source.
//! The id of each created record is minted from the prefix of the mutation, the number of the copy and the position of the source in id
//! order, so no clock and no counter is involved. An in-place image is the sparse patch of what a map changes of its sources and the
//! absolute base states an exact inverse restores.

use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements;
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::{placement_diff, restorey, storey_of, Placement, Refusal};
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::host_length;
use crate::standards::v1::subsets::any::schema::mutations::modify::map::{self, Image, Map};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::{Assigned, Entry, KeyedDelta, Patch};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::WallPatch;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ComponentOverride, CurtainPanelOverride, Group, ModelSnapshot, Opening, WallSweep};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{EndJoin, Point2, TopConstraint};
use protocol::OutcomeCode;
use std::collections::{BTreeMap, BTreeSet};

/// 🔢️ The most records and data rows one mutation may create: what one delete restores (the inverse of every copy), so that undoing a copy never meets the bound of a removal.
pub const MAX_CREATED: usize = semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::INVERSE_ROWS;

//#region 🔖️Sources
/// 🧲️ What a modify mutation acts on: the placed elements it names, in id order, the openings hosted by them and the curtain panel overrides of the curtain walls among them and the wall sweeps of the walls among them, all in id order.
#[derive(Clone, Debug, PartialEq)]
pub struct Sources {
    pub elements: Vec<String>,
    pub openings: Vec<String>,
    pub overrides: Vec<String>,
    pub sweeps: Vec<String>,
    pub component_overrides: Vec<String>,
}

/// 🧲️ The sources named by `ids`: an empty selection is `Invariant`, an unknown id `TargetMissing`, an element without a placement
/// (a site, a building, a storey) `Invariant`. An opening is acted on with its host, never alone, because it follows its host by inference.
pub fn sources(base: &ModelSnapshot, ids: &[String]) -> Result<Sources, Refusal> {
    if ids.is_empty() {
        return Err(Refusal::new(OutcomeCode::Invariant, "No element is selected.", ["ids"]));
    }
    let wanted: BTreeSet<&String> = ids.iter().collect();
    let (mut elements, mut loose) = (Vec::new(), Vec::new());
    for id in wanted {
        if semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::placement(base, id).is_some() {
            elements.push(id.clone());
        } else if base.openings.contains_key(id) {
            loose.push(id.clone());
        } else if semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::exists(base, id) {
            return Err(Refusal::new(OutcomeCode::Invariant, format!("Element \"{id}\" has no placement of its own."), [id.clone()]));
        } else {
            return Err(Refusal::new(OutcomeCode::TargetMissing, format!("Element \"{id}\" does not exist."), [id.clone()]));
        }
    }
    let openings: Vec<String> = base.openings.iter().filter(|(_, opening)| elements.contains(&opening.host)).map(|(id, _)| id.clone()).collect();
    if let Some(orphan) = loose.iter().find(|id| !openings.contains(id)) {
        return Err(Refusal::new(OutcomeCode::Invariant, format!("Opening \"{orphan}\" is acted on together with its host, never alone."), [orphan.clone()]));
    }
    let overrides: Vec<String> = base.curtain_panel_overrides.iter().filter(|(_, row)| elements.contains(&row.curtain)).map(|(id, _)| id.clone()).collect();
    let sweeps: Vec<String> = base.wall_sweeps.iter().filter(|(_, row)| elements.contains(&row.host)).map(|(id, _)| id.clone()).collect();
    let component_overrides: Vec<String> = base.component_overrides.iter().filter(|(_, row)| elements.contains(&row.component)).map(|(key, _)| key.clone()).collect();
    Ok(Sources { elements, openings, overrides, sweeps, component_overrides })
}
//#endregion 🔖️Sources

//#region 🔖️Minting
/// 🪪️ The id of the record created for the source at position `ordinal` (elements first, then their openings, both in id order) by copy
/// number `copy` (the first copy is 1) of the mutation with id prefix `prefix`.
pub fn mint(prefix: &str, copy: u32, ordinal: usize) -> String {
    format!("{prefix}-{copy}-{ordinal}")
}

fn free_name(name: &str, used: &BTreeSet<String>) -> String {
    let number = name.parse::<u64>().ok();
    (1u64..).map(|step| number.map_or_else(|| format!("{name}-{step}"), |number| number.saturating_add(step).to_string())).find(|candidate| !used.contains(candidate)).unwrap_or_default()
}
//#endregion 🔖️Minting

//#region 🔖️Copies
/// 👯️ The created records of a set of copies: the sparse diff, the minted ids of the copied elements in creation order and how many
/// openings were carried along.
#[derive(Clone, Debug, PartialEq)]
pub struct Built {
    pub diff: ModelDiff,
    pub roots: Vec<String>,
    pub carried: usize,
}

fn created<T: Clone + PartialEq, P: Patch<T>>(slot: &mut Option<KeyedDelta<T, P>>, id: &str, record: T) {
    slot.get_or_insert_with(KeyedDelta::default).0.insert(id.to_string(), Entry::Created(record));
}

fn insert(diff: &mut ModelDiff, id: &str, image: Image) {
    match image {
        Image::Wall(row) => created(&mut diff.walls, id, row),
        Image::CurtainWall(row) => created(&mut diff.curtain_walls, id, row),
        Image::Column(row) => created(&mut diff.columns, id, row),
        Image::Beam(row) => created(&mut diff.beams, id, row),
        Image::Slab(row) => created(&mut diff.slabs, id, row),
        Image::Ceiling(row) => created(&mut diff.ceilings, id, row),
        Image::Roof(row) => created(&mut diff.roofs, id, row),
        Image::Stair(row) => created(&mut diff.stairs, id, row),
        Image::Railing(row) => created(&mut diff.railings, id, row),
        Image::Ramp(row) => created(&mut diff.ramps, id, row),
        Image::Component(row) => created(&mut diff.components, id, row),
        Image::Mep(row) => created(&mut diff.mep_elements, id, row),
        Image::Space(row) => created(&mut diff.spaces, id, row),
        Image::Grid(row) => created(&mut diff.grids, id, row),
    }
}

fn data(base: &ModelSnapshot, diff: &mut ModelDiff, from: &str, to: &str) -> usize {
    let mut rows = 0;
    if let Some(set) = base.properties.get(from) {
        rows += set.values().map(|properties| properties.len()).sum::<usize>();
        created(&mut diff.properties, to, set.clone());
    }
    if let Some(classification) = base.classifications.get(from) {
        rows += classification.len();
        created(&mut diff.classifications, to, classification.clone());
    }
    rows
}

fn free(base: &ModelSnapshot, id: &str) -> Result<(), Refusal> {
    match semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(base, id) {
        Some(noun) => Err(Refusal::new(OutcomeCode::DuplicateId, format!("{noun} \"{id}\" already exists."), ["prefix".to_string()])),
        None => Ok(()),
    }
}

/// 👯️ One copy of the sources per map: the image of every source element, the openings of a copied wall or curtain wall hosted on its
/// copy and the data of every source. A copied space takes the next free number of its storey and a copied grid line the next free label
/// of its building, because both are unique. A copy whose minted id is taken, or a stair with a fixed hand under a reflection, is refused.
pub fn duplicate(base: &ModelSnapshot, ids: &[String], prefix: &str, maps: &[Map]) -> Result<Built, Refusal> {
    if prefix.trim().is_empty() {
        return Err(Refusal::new(OutcomeCode::Invariant, "A copy needs a non-blank id prefix.", ["prefix"]));
    }
    let found = sources(base, ids)?;
    if (found.elements.len() + found.openings.len() + found.overrides.len() + found.sweeps.len() + found.component_overrides.len()) * maps.len() > MAX_CREATED {
        return Err(Refusal::new(OutcomeCode::Invariant, format!("A mutation creates at most {MAX_CREATED} records."), ["ids"]));
    }
    let mut diff = ModelDiff::default();
    let mut roots = Vec::new();
    let mut rows = 0usize;
    let mut numbers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut labels: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (index, map) in maps.iter().enumerate() {
        let copy = index as u32 + 1;
        let mut hosts: BTreeMap<String, String> = BTreeMap::new();
        for (ordinal, id) in found.elements.iter().enumerate() {
            let minted = mint(prefix, copy, ordinal);
            free(base, &minted)?;
            let mut image = map::image(base, id, map)?;
            match &mut image {
                Image::Space(space) => {
                    let used = numbers.entry(space.storey.clone()).or_insert_with(|| base.spaces.values().filter(|row| row.storey == space.storey).map(|row| row.number.clone()).collect());
                    space.number = free_name(&space.number, used);
                    used.insert(space.number.clone());
                }
                Image::Grid(grid) => {
                    let used = labels.entry(grid.building.clone()).or_insert_with(|| base.grids.values().filter(|row| row.building == grid.building).map(|row| row.label.clone()).collect());
                    grid.label = free_name(&grid.label, used);
                    used.insert(grid.label.clone());
                }
                _ => {}
            }
            insert(&mut diff, &minted, image);
            rows += 1 + data(base, &mut diff, id, &minted);
            hosts.insert(id.clone(), minted.clone());
            roots.push(minted);
        }
        for (id, minted) in &hosts {
            if let Some(wall) = base.components.get(id).and_then(|row| row.host.as_ref()).and_then(|host| hosts.get(host)) {
                if let Some(Entry::Created(copied)) = diff.components.as_mut().and_then(|delta| delta.0.get_mut(minted)) {
                    copied.host = Some(wall.clone());
                }
            }
            if let Some(element) = base.railings.get(id).and_then(|row| row.host.as_ref()).and_then(|host| hosts.get(&host.element)) {
                if let Some(Entry::Created(copied)) = diff.railings.as_mut().and_then(|delta| delta.0.get_mut(minted)) {
                    if let Some(host) = copied.host.as_mut() {
                        host.element = element.clone();
                    }
                }
            }
        }
        for key in &found.component_overrides {
            let record = &base.component_overrides[key];
            let owner = hosts[&record.component].clone();
            let minted = format!("{owner}.{}", record.name);
            free(base, &minted)?;
            created(&mut diff.component_overrides, &minted, ComponentOverride { component: owner, ..record.clone() });
            rows += 1;
        }
        for (position, id) in found.openings.iter().enumerate() {
            let minted = mint(prefix, copy, found.elements.len() + position);
            free(base, &minted)?;
            let opening = &base.openings[id];
            let length = host_length(base, &opening.host).ok_or_else(|| Refusal::new(OutcomeCode::TargetMissing, format!("Host \"{}\" of opening \"{id}\" does not exist.", opening.host), [id.clone()]))?;
            let moved = map::opening(opening, length, base.curtain_walls.contains_key(&opening.host), map);
            created(&mut diff.openings, &minted, Opening { host: hosts[&opening.host].clone(), ..moved });
            rows += 1 + data(base, &mut diff, id, &minted);
        }
        for (position, id) in found.overrides.iter().enumerate() {
            let minted = mint(prefix, copy, found.elements.len() + found.openings.len() + position);
            free(base, &minted)?;
            let record = &base.curtain_panel_overrides[id];
            created(&mut diff.curtain_panel_overrides, &minted, CurtainPanelOverride { curtain: hosts[&record.curtain].clone(), ..record.clone() });
            rows += 1;
        }
        for (position, id) in found.sweeps.iter().enumerate() {
            let minted = mint(prefix, copy, found.elements.len() + found.openings.len() + found.overrides.len() + position);
            free(base, &minted)?;
            let record = &base.wall_sweeps[id];
            created(&mut diff.wall_sweeps, &minted, WallSweep { host: hosts[&record.host].clone(), ..record.clone() });
            rows += 1 + data(base, &mut diff, id, &minted);
        }
        for (position, (_, group)) in base.groups.iter().filter(|(_, group)| group.members.iter().all(|member| hosts.contains_key(member))).enumerate() {
            let minted = format!("{prefix}-{copy}-g{position}");
            free(base, &minted)?;
            let mut members: Vec<String> = group.members.iter().map(|member| hosts[member].clone()).collect();
            members.sort();
            created(&mut diff.groups, &minted, Group { name: group.name.clone(), members });
        }
    }
    if rows > MAX_CREATED {
        return Err(Refusal::new(OutcomeCode::Invariant, format!("A mutation creates at most {MAX_CREATED} records and data rows, so that one delete restores them."), ["ids"]));
    }
    Ok(Built { diff, roots, carried: found.openings.len() * maps.len() })
}
//#endregion 🔖️Copies

//#region 🔖️Storeys
/// 🏷️ `name` when nothing uses it, else the next free one.
fn unused_or_next(name: &str, used: &BTreeSet<String>) -> String {
    if used.contains(name) { free_name(name, used) } else { name.to_string() }
}

/// 🪜️ Why standing copies on storeys is refused.
pub enum Rebase {
    Selection(Refusal),
    StoreyMissing(String),
    HostLeft(String),
}

/// 🏘️ The records one target adds and the ids of its copied elements, in the id order of their sources.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub diff: ModelDiff,
    pub roots: Vec<String>,
}

/// 🏙️ One part per target storey and how many openings were carried along.
#[derive(Clone, Debug, PartialEq)]
pub struct Rebased {
    pub parts: Vec<Part>,
    pub carried: usize,
}

fn stack(model: &ModelSnapshot, building: &str) -> Vec<String> {
    let mut rows: Vec<(i32, &String)> = model.storeys.iter().filter(|(_, storey)| storey.building == building).map(|(id, storey)| (storey.level, id)).collect();
    rows.sort();
    rows.into_iter().map(|(_, id)| id.clone()).collect()
}

fn level_of(models: &[&ModelSnapshot], storey: &str) -> Option<(String, i64)> {
    models.iter().find_map(|model| {
        let building = &model.storeys.get(storey)?.building;
        let at = stack(model, building).iter().position(|candidate| candidate == storey)?;
        Some((building.clone(), i64::try_from(at).ok()?))
    })
}

/// 🛗️ Where an element of `from` stands when the lowest source storey `origin` goes to `target`: the same number of levels away, on the target itself across buildings.
fn shifted(base: &ModelSnapshot, records: &ModelSnapshot, from: &str, origin: &str, target: &str) -> Option<String> {
    let models = [base, records];
    let (Some((building, at)), Some((anchor, low)), Some((goal, to))) = (level_of(&models, from), level_of(&models, origin), level_of(&[base], target)) else {
        return base.storeys.contains_key(target).then(|| target.to_string());
    };
    if building != anchor {
        return Some(target.to_string());
    }
    usize::try_from(to + at - low).ok().and_then(|index| stack(base, &goal).get(index).cloned())
}

/// 🔝️ The top of a copy that moved storeys: a storey above follows by the same levels, an attachment to an element that was not copied becomes the top of its storey.
fn retop(top: &mut TopConstraint, copies: &BTreeMap<String, String>, storey: &impl Fn(&str) -> Option<String>, moved: bool) {
    let next = match top {
        TopConstraint::Storey { storey: named, offset } if moved => Some(storey(named).map_or(TopConstraint::StoreyTop { offset: *offset }, |storey| TopConstraint::Storey { storey, offset: *offset })),
        TopConstraint::Roof { roof: named, offset } | TopConstraint::Slab { slab: named, offset } | TopConstraint::Ceiling { ceiling: named, offset } => match copies.get(named.as_str()) {
            Some(copy) => {
                *named = copy.clone();
                None
            }
            None => moved.then_some(TopConstraint::StoreyTop { offset: *offset }),
        },
        _ => None,
    };
    if let Some(next) = next {
        *top = next;
    }
}

macro_rules! edit {
    ($model:ident, $field:ident, $id:expr, $row:ident => $body:block) => {
        if let Some(mut $row) = $model.$field.get($id).cloned() {
            $body
            $model.$field.cold_insert($id.to_string(), $row);
        }
    };
}

macro_rules! refreshed {
    ($diff:ident, $model:ident, $($field:ident),+) => {$(
        for (id, entry) in $diff.$field.iter_mut().flat_map(|delta| delta.0.iter_mut()) {
            if let (Entry::Created(row), Some(now)) = (entry, $model.$field.get(id)) {
                *row = now.clone();
            }
        }
    )+};
}

/// 🏘️ One copy of the elements per target (`None` keeps every element on its storey), translated by `vector`, with the ids of target `n` minted from `prefix-n`. The records
/// are read from `records`, placed into `base`: elements keep their level offsets from the lowest source storey, their tops, attachments and hosts follow their copies or are
/// released, and spaces and grid lines take the next free number and label.
pub fn rebased(base: &ModelSnapshot, records: &ModelSnapshot, ids: &[String], vector: Point2, targets: &[Option<String>], prefix: &str) -> Result<Rebased, Rebase> {
    let found = sources(records, ids).map_err(Rebase::Selection)?;
    let origin = found.elements.iter().filter_map(|id| storey_of(records, id)).min_by_key(|id| records.storeys.get(id).map(|row| row.level));
    let unfit = || Rebase::Selection(Refusal::new(OutcomeCode::Invariant, "The copies do not fit the model.", ["ids"]));
    let mut after = base.clone();
    let mut result = Rebased { parts: Vec::new(), carried: 0 };
    for (ordinal, target) in targets.iter().enumerate() {
        let built = duplicate(records, ids, &format!("{prefix}-{ordinal}"), &[Map::Translate(vector)]).map_err(Rebase::Selection)?;
        let mut copy = protocol::apply_diff_cold(&built.diff, records).map_err(|_| unfit())?;
        let copies: BTreeMap<String, String> = found.elements.iter().cloned().zip(built.roots.iter().cloned()).collect();
        for (source, id) in &copies {
            let Some(from) = storey_of(records, source) else { continue };
            let storey = |named: &str| match target {
                Some(target) => shifted(base, records, named, origin.as_deref().unwrap_or(named), target),
                None => Some(named.to_string()),
            };
            let to = storey(&from).filter(|to| base.storeys.contains_key(to)).ok_or_else(|| Rebase::StoreyMissing(target.clone().unwrap_or_else(|| from.clone())))?;
            let moved = to != from;
            if let Some(diff) = restorey(&copy, id, &to).filter(|_| moved) {
                copy = protocol::apply_diff_cold(&diff, &copy).map_err(|_| unfit())?;
            }
            edit!(copy, walls, id, row => {
                retop(&mut row.top, &copies, &storey, moved);
                row.base_slab = row.base_slab.and_then(|slab| copies.get(&slab).cloned().or((!moved).then_some(slab)));
            });
            edit!(copy, curtain_walls, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, columns, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, stairs, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, ramps, id, row => { retop(&mut row.top, &copies, &storey, moved); });
            edit!(copy, components, id, row => {
                if moved && row.host.as_ref().is_some_and(|host| !copies.values().any(|copy| copy == host)) {
                    row.host = None;
                }
            });
            edit!(copy, railings, id, row => {
                if moved && row.host.as_ref().is_some_and(|host| !copies.values().any(|copy| *copy == host.element)) {
                    if row.path.len() < 2 {
                        return Err(Rebase::HostLeft(source.clone()));
                    }
                    row.host = None;
                }
            });
            edit!(copy, spaces, id, row => {
                let original = records.spaces.get(source).map_or_else(|| row.number.clone(), |space| space.number.clone());
                row.number = unused_or_next(&original, &after.spaces.values().filter(|space| space.storey == row.storey).map(|space| space.number.clone()).collect());
            });
        }
        for (source, id) in &copies {
            edit!(copy, grids, id, row => {
                let original = records.grids.get(source).map_or_else(|| row.label.clone(), |grid| grid.label.clone());
                row.label = unused_or_next(&original, &after.grids.values().filter(|grid| grid.building == row.building).map(|grid| grid.label.clone()).collect());
            });
        }
        let mut diff = built.diff;
        refreshed!(diff, copy, walls, curtain_walls, columns, beams, slabs, ceilings, roofs, stairs, railings, ramps, components, mep_elements, spaces, grids);
        after = protocol::apply_diff_cold(&diff, &after).map_err(|_| unfit())?;
        result.carried += built.carried;
        result.parts.push(Part { diff, roots: built.roots });
    }
    Ok(result)
}
//#endregion 🔖️Storeys

//#region 🔖️InPlace
/// 🪞️ The image of the sources written onto them: the sparse diff, and the absolute base states an exact inverse restores (the
/// placements of the changed elements and openings, with the flight of a stair, and the join preferences of the changed walls).
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub diff: ModelDiff,
    pub before: BTreeMap<String, Placement>,
    pub joins: BTreeMap<String, (Option<EndJoin>, Option<EndJoin>)>,
    pub carried: usize,
}

impl Placed {
    /// 🕳️ Whether the map changes none of the sources.
    pub fn is_empty(&self) -> bool {
        self.before.is_empty() && self.joins.is_empty()
    }
}

fn patch_wall(diff: &mut ModelDiff, id: &str, edit: impl FnOnce(&mut WallPatch)) {
    if let Entry::Patched(patch) = diff.walls.get_or_insert_with(KeyedDelta::default).0.entry(id.to_string()).or_insert_with(|| Entry::Patched(WallPatch::default())) {
        edit(patch);
    }
}

/// 🪞️ The sources moved by `map` where they stand: one sparse patch per element holding exactly the fields the map changes (placement,
/// the flight of a mirrored stair, the join preferences of a mirrored wall) and one per opening holding its offset and flips.
pub fn in_place(base: &ModelSnapshot, ids: &[String], map: &Map) -> Result<Placed, Refusal> {
    let found = sources(base, ids)?;
    let (mut before, mut after) = (BTreeMap::new(), BTreeMap::new());
    let mut joins: BTreeMap<String, (Option<EndJoin>, Option<EndJoin>)> = BTreeMap::new();
    let mut next_joins: BTreeMap<String, (Option<EndJoin>, Option<EndJoin>)> = BTreeMap::new();
    for id in &found.elements {
        let image = map::image(base, id, map)?;
        let (was, now) = (semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::placement(base, id).unwrap_or_else(|| image.placement()), image.placement());
        if was != now {
            before.insert(id.clone(), was);
            after.insert(id.clone(), now);
        }
        if let (Image::Wall(row), Some(old)) = (&image, base.walls.get(id)) {
            if (old.start_join, old.end_join) != (row.start_join, row.end_join) {
                joins.insert(id.clone(), (old.start_join, old.end_join));
                next_joins.insert(id.clone(), (row.start_join, row.end_join));
            }
        }
    }
    for id in &found.openings {
        let opening = &base.openings[id];
        let length = host_length(base, &opening.host).ok_or_else(|| Refusal::new(OutcomeCode::TargetMissing, format!("Host \"{}\" of opening \"{id}\" does not exist.", opening.host), [id.clone()]))?;
        let moved = map::opening(opening, length, base.curtain_walls.contains_key(&opening.host), map);
        let (was, now) = (Placement::Opening { offset: opening.offset, flip_hand: opening.flip_hand, flip_facing: opening.flip_facing }, Placement::Opening { offset: moved.offset, flip_hand: moved.flip_hand, flip_facing: moved.flip_facing });
        if was != now {
            before.insert(id.clone(), was);
            after.insert(id.clone(), now);
        }
    }
    let mut diff = placement_diff(&before, &after);
    for (id, (start, end)) in &next_joins {
        let old = joins[id.as_str()];
        patch_wall(&mut diff, id, |patch| {
            patch.start_join = (old.0 != *start).then(|| Assigned::new(*start));
            patch.end_join = (old.1 != *end).then(|| Assigned::new(*end));
        });
    }
    Ok(Placed { diff, before, joins, carried: found.openings.len() })
}
//#endregion 🔖️InPlace
