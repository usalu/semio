//! 🧊️ Windowed inventories and directed incidences of owned CAD boundary topology.

use super::{ui_key, ui_label};
use semio_plugin::{tree_window_indexed_item, Buildable, HasBase, MeshData, PluginAssemblyError, TreeWindows, UiAssemblyResult};
use semio_plugin::plugin_app_close_prelude::BuiltNode;
use semio_s_artifact_cad_cad_kit::world_scene::{component_source, labelled_topology};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_ui_contract as ui;
use semio_ui_locale::Locale;
use std::{cell::OnceCell, collections::HashMap};

pub(super) const KEY: &str = "brep";

#[derive(Clone, Copy)]
enum Kind { Solid, Shell, Face, Loop, Coedge, Edge, Vertex }

const KINDS: [Kind; 7] = [Kind::Solid, Kind::Shell, Kind::Face, Kind::Loop, Kind::Coedge, Kind::Edge, Kind::Vertex];

type Wording = (&'static str, &'static str);

fn local(locale: Locale, (en, de): Wording) -> &'static str {
    match locale { Locale::De => de, _ => en }
}

impl Kind {
    fn group(self) -> (&'static str, Wording, Wording) {
        match self {
            Self::Solid => ("solids", ("Solids", "Volumenkörper"), ("Solid", "Volumenkörper")),
            Self::Shell => ("shells", ("Shells", "Schalen"), ("Shell", "Schale")),
            Self::Face => ("faces", ("Faces", "Flächen"), ("Face", "Fläche")),
            Self::Loop => ("loops", ("Loops", "Schleifen"), ("Loop", "Schleife")),
            Self::Coedge => ("coedges", ("Coedges", "Ko-Kanten"), ("Coedge", "Ko-Kante")),
            Self::Edge => ("edges", ("Edges", "Kanten"), ("Edge", "Kante")),
            Self::Vertex => ("vertices", ("Vertices", "Eckpunkte"), ("Vertex", "Eckpunkt")),
        }
    }

    fn pick(self) -> Option<(usize, &'static str)> {
        match self {
            Self::Vertex => Some((0, "vertex")),
            Self::Edge => Some((1, "edge")),
            Self::Face => Some((2, "face")),
            _ => None,
        }
    }

    fn count(self, b: &SemioBrepSnapshot) -> usize {
        match self {
            Self::Solid => b.solids.len(),
            Self::Shell => b.shells.len(),
            Self::Face => b.faces.len(),
            Self::Loop => b.loops.len(),
            Self::Coedge => b.coedges.len(),
            Self::Edge => b.edges.len(),
            Self::Vertex => b.vertices.len(),
        }
    }

    fn id(self, b: &SemioBrepSnapshot, i: usize) -> &str {
        match self {
            Self::Solid => &b.solids[i].id,
            Self::Shell => &b.shells[i].id,
            Self::Face => &b.faces[i].id,
            Self::Loop => &b.loops[i].id,
            Self::Coedge => &b.coedges[i].id,
            Self::Edge => &b.edges[i].id,
            Self::Vertex => &b.vertices[i].id,
        }
    }

    fn degree(self, b: &SemioBrepSnapshot, i: usize) -> usize {
        match self {
            Self::Solid => b.solids[i].shells.len(),
            Self::Shell => b.shells[i].faces.len(),
            Self::Face => usize::from(!b.faces[i].outer_loop.is_empty()) + b.faces[i].inner_loops.len(),
            Self::Loop => b.loops[i].edges.len(),
            Self::Coedge => 4,
            Self::Edge => 2,
            Self::Vertex => 0,
        }
    }

    fn incidence(self, b: &SemioBrepSnapshot, i: usize, n: usize) -> (Kind, &str, Wording, bool) {
        use Kind::*;
        match self {
            Solid => {
                let r = &b.solids[i].shells[n];
                (Shell, &r.shell, if r.is_void { ("Void shell", "Hohlraumschale") } else { ("Outer shell", "Außenschale") }, true)
            }
            Shell => {
                let r = &b.shells[i].faces[n];
                (Face, &r.face, direction(r.orientation), true)
            }
            Face => {
                let r = &b.faces[i];
                let outer = usize::from(!r.outer_loop.is_empty());
                if n < outer { (Loop, &r.outer_loop, ("Outer loop", "Außenschleife"), true) }
                else { (Loop, &r.inner_loops[n - outer], ("Inner loop", "Innenschleife"), true) }
            }
            Loop => {
                let r = &b.loops[i].edges[n];
                (Edge, &r.edge, direction(r.orientation), true)
            }
            Coedge => {
                let r = &b.coedges[i];
                match n {
                    0 => (Edge, &r.edge, direction(r.forward), true),
                    1 => (Loop, &r.loop_id, ("Owning loop", "Zugehörige Schleife"), false),
                    2 => (Coedge, &r.next, ("Next coedge", "Nächste Ko-Kante"), false),
                    _ => (Coedge, &r.prev, ("Previous coedge", "Vorherige Ko-Kante"), false),
                }
            }
            Edge => {
                let r = &b.edges[i];
                if n == 0 { (Vertex, &r.start_vertex, ("Start", "Anfang"), false) }
                else { (Vertex, &r.end_vertex, ("End", "Ende"), false) }
            }
            Vertex => unreachable!("a vertex has no incidences"),
        }
    }
}

fn direction(forward: bool) -> Wording {
    if forward { ("Forward", "Vorwärts") } else { ("Reversed", "Umgekehrt") }
}

fn item(key: &str, title: &str) -> UiAssemblyResult<ui::TreeItemBuilder> {
    ui::tree_item(ui_label(title)?).try_id(key)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "CAD topology tree key admission failed"))
}

fn leaf(item: ui::TreeItemBuilder) -> UiAssemblyResult<BuiltNode> {
    item.try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "CAD topology tree item admission failed"))
}

pub(super) fn snapshot<'a>(object: &CadObject, geometry: Option<&'a CadGeometry>) -> Option<&'a SemioBrepSnapshot> {
    let b = geometry?.owned_breps.get(object.solid_handle.as_deref()?)?.0.as_deref()?;
    KINDS.iter().any(|kind| kind.count(b) != 0).then_some(b)
}

pub(super) fn branch(windows: &TreeWindows<'_>, object: &CadObject, geometry: Option<&CadGeometry>, brep: &SemioBrepSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let tree = Topology {
        windows, object, brep, locale,
        indices: Default::default(), visible_labels: Default::default(), source: OnceCell::new(),
        labelled: (object.visible && !object.locked).then(|| labelled_topology(object, geometry)).flatten(),
    };
    let groups = KINDS.into_iter().filter(|kind| kind.count(brep) != 0);
    tree_window_indexed_item(windows, item(KEY, local(locale, ("Boundary representation", "Randdarstellung")))?, KEY, false, groups.clone().count(), |i| {
        let kind = groups.clone().nth(i).expect("a windowed group is in bounds");
        let (key, title, _) = kind.group();
        tree_window_indexed_item(windows, item(key, local(locale, title))?, key, false, kind.count(brep), |index| {
            let id = kind.id(brep, index);
            let pick = tree.pick_key(kind, id);
            let key = pick.as_deref().map_or_else(|| format!("entity-{id}"), str::to_owned);
            tree.entity(kind, id, Some(index), &key, &format!("{}-{index}", kind.group().0), pick.is_some(), None)
        })
    })
}

struct Topology<'a, 'view> {
    windows: &'a TreeWindows<'view>,
    object: &'a CadObject,
    brep: &'a SemioBrepSnapshot,
    locale: Locale,
    indices: [OnceCell<HashMap<&'a str, usize>>; 7],
    visible_labels: [OnceCell<HashMap<&'a str, Option<usize>>>; 3],
    labelled: Option<(&'a str, &'a MeshData)>,
    source: OnceCell<(String, String)>,
}

impl Topology<'_, '_> {
    fn pick_key(&self, kind: Kind, id: &str) -> Option<String> {
        let (slot, granularity) = kind.pick()?;
        let (handle, mesh) = self.labelled?;
        if id.parse::<u64>().ok().filter(|label| *label != 0)?.to_string() != id {
            return None;
        }
        let labels = mesh.component_references.get(granularity)?;
        let index = self.visible_labels[slot].get_or_init(|| {
            let mut by_id = HashMap::with_capacity(labels.len());
            for (index, label) in labels.iter().enumerate() {
                by_id.entry(label.as_str()).and_modify(|previous| *previous = None).or_insert(Some(index));
            }
            by_id
        }).get(id).copied().flatten()?;
        let (handle, revision) = self.source.get_or_init(|| component_source(handle, mesh));
        Some(format!("{}.{granularity}.{index}~{handle}~{id}~{revision}", self.object.id))
    }

    fn entity(&self, kind: Kind, id: &str, ordinal: Option<usize>, key: &str, occurrence: &str, pick: bool, relation: Option<Wording>) -> UiAssemblyResult<BuiltNode> {
        let (_, _, title) = kind.group();
        let count = ordinal.map_or(0, |i| kind.degree(self.brep, i));
        let leaf_key = (count == 0 && !pick).then(|| format!("brep:{}:{occurrence}", self.object.id));
        let key = leaf_key.as_deref().unwrap_or(key);
        let mut row = item(key, &format!("{} {id}", local(self.locale, title)))?;
        if let Some(relation) = relation {
            row = row.description(ui_key(local(self.locale, relation))?);
        }
        if pick {
            row = row.granularity(ui_key(kind.pick().expect("a pickable entity has a granularity").1)?);
        }
        let Some(i) = ordinal else { return leaf(row) };
        if count == 0 { return leaf(row); }
        tree_window_indexed_item(self.windows, row, key, false, count, |index| {
            let (target, id, relation, descend) = kind.incidence(self.brep, i, index);
            let ordinal = if descend {
                self.indices[target as usize].get_or_init(|| (0..target.count(self.brep))
                    .map(|i| (target.id(self.brep, i), i)).collect()).get(id).copied()
            } else {
                None
            };
            self.entity(target, id, ordinal, &format!("use-{index}"), &format!("{occurrence}-{index}"), false, Some(relation))
        })
    }
}
