//! 👪️ IfcGroup of object type `SemioGroup`, and a plain IfcGroup without an object type, become element groups. Members that were not imported are left out,
//! an element of two groups stays in the first, and a nested group is flattened into the one that holds it.

use crate::standards::v1::subsets::any::io::import::ifc::Import;
use crate::standards::v1::subsets::any::io::import::ifc::data::label;
use crate::standards::v1::subsets::any::io::import::ifc::spatial::authoring_of;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::reader::{refs, text};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Group;
use semio_s_artifact_stdio_contract::part21::Part21Value;
use std::collections::{BTreeMap, BTreeSet};

/// 👪️ Reads the element groups after every element has been imported.
pub fn read(i: &mut Import<'_>) {
    let kinds: BTreeMap<u64, (String, String)> = i.doc.rows("IFCGROUP").into_iter().map(|(instance, args)| (instance.id, (text(args, 2), text(args, 4)))).collect();
    let mut assigned: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (_, args) in i.doc.rows("IFCRELASSIGNSTOGROUP") {
        let Some(group) = args.get(6).and_then(Part21Value::as_ref_id) else { continue };
        assigned.entry(group).or_default().extend(refs(args, 4));
    }
    let held: BTreeSet<u64> = assigned.iter().filter(|(group, _)| kinds.contains_key(*group)).flat_map(|(_, parts)| parts).copied().collect();
    let mut order: Vec<u64> = kinds.keys().copied().collect();
    order.sort_by_key(|entity| (held.contains(entity), *entity));
    let (mut taken_members, mut flattened): (BTreeSet<String>, BTreeSet<u64>) = (BTreeSet::new(), BTreeSet::new());
    for entity in &order {
        let (name, kind) = &kinds[entity];
        if !(kind == "SemioGroup" || kind.is_empty()) || flattened.contains(entity) {
            continue;
        }
        let rows = authoring_of(&i.doc, *entity);
        let id = label(&rows, "Id").filter(|id| semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(&i.model, id).is_none()).unwrap_or_else(|| Import::unused(&format!("group-{}", Import::slug(name)), |id| semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::taken(&i.model, id).is_some()));
        let mut pending = assigned.get(entity).cloned().unwrap_or_default();
        let (mut members, mut seen, mut nested) = (BTreeSet::new(), BTreeSet::from([*entity]), false);
        while let Some(part) = pending.pop() {
            if kinds.contains_key(&part) {
                nested = true;
                flattened.insert(part);
                if seen.insert(part) {
                    pending.extend(assigned.get(&part).cloned().unwrap_or_default());
                }
                continue;
            }
            let Some(member) = i.ids.get(&part).filter(|member| semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::placement(&i.model, member).is_some() && !i.model.openings.contains_key(member.as_str()) && !i.model.grids.contains_key(member.as_str())).cloned() else { continue };
            if taken_members.contains(&member) {
                i.notes.push(format!("Element {member} is in two IFC groups; it stays in the first"));
                continue;
            }
            members.insert(member);
        }
        if members.is_empty() {
            i.skip("IFCGROUP", &id, "No member of the group was imported");
            continue;
        }
        if nested {
            i.notes.push(format!("IFCGROUP {id}: nested groups were flattened into it"));
        }
        taken_members.extend(members.iter().cloned());
        i.model.groups.cold_insert(id, Group { name: if name.is_empty() { format!("#{entity}") } else { name.clone() }, members: members.into_iter().collect() });
    }
}
