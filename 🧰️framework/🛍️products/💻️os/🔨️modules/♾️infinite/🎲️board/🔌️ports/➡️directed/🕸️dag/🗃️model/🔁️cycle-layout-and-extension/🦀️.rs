//! 🔁️ Cycle, layout and extension of the DAG model: cycle detection, the DAG layout, the DAG extension and the level of detail constants and indices. See [`super`].

use super::*;

// #endregion 🔖️IoNode

// #region 🔖️Acyclicity
/// 🚫️ Returns true when adding `source -> target` would create a cycle.
pub fn would_create_cycle(existing: &[(String, String)], source: &str, target: &str) -> bool {
    ::semio_framework_graph_algorithms::would_create_cycle_ids(existing, source, target)
}

// #endregion 🔖️Acyclicity

/// 🌳️ Applies original layered geometry directly to admitted DAG records.
pub fn apply_dag_layout(snapshot:&mut DagHostSnapshot,opts:&DagLayoutOptions,control:&mut LayoutControl<'_>)->Result<(),DagError>{
 if snapshot.schema!="dag.hostDocument"{return Err(DagError::SchemaMismatch);}
 let ids:HashSet<String>=snapshot.nodes.iter().map(|n|n.id.clone()).collect();
 let mut handle_owners=HashMap::new();for node in &snapshot.nodes{for port in node.inputs().iter().chain(node.outputs().iter()){handle_owners.insert(format!("{}@{}",node.id,port.id),node.id.clone());}}
 let resolve=|key:&str|handle_owners.get(key).cloned().or_else(||ids.contains(key).then(||key.to_owned())).or_else(||key.split('@').next().filter(|base|ids.contains(*base)).map(str::to_owned)).unwrap_or_else(||key.to_owned());
 let directed:Vec<(String,String)>=snapshot.edges.iter().filter_map(|e|{let a=resolve(&e.source);let b=resolve(&e.target);(a!=b&&ids.contains(&a)&&ids.contains(&b)).then_some((a,b))}).collect();
 let positions=layered_positions(&ids,&directed,opts,control).map_err(|e|DagError::Json(e.to_string()))?;
 for node in &mut snapshot.nodes{if let Some(&(x,y))=positions.get(&node.id){node.x=x;node.y=y;}}
 let across=matches!(opts.orientation,DagLayoutOrientation::LeftRight);
 let mut boxes:Vec<(f64,f64,f64,f64)>=snapshot.nodes.iter().map(|n|if across{(n.x,n.y,n.width,n.height)}else{(n.y,n.x,n.height,n.width)}).collect();
 dag_spread_columns(&mut boxes,opts.layer_spacing-DAG_MIN_NODE_WIDTH);
 for(node,found)in snapshot.nodes.iter_mut().zip(boxes){(node.x,node.y)=if across{(found.0,found.1)}else{(found.1,found.0)};}Ok(())
}

// #endregion 🔖️Layout

// #region 🔖️GraphExtension
/// 🧩️ DAG-specific graph extension marker.
pub struct DagExtension;

impl canvas::CanvasExtension for DagExtension {
    fn extension_id(&self) -> &str {
        "dag"
    }
}

impl GraphExtension for DagExtension {}

// #endregion 🔖️GraphExtension

pub(super) const DAG_LODS: &[Lod; 6] = &[
    Lod { id: "minimap", name: "Minimap", description: "Blocks in category colour.", max_zoom: 0.40 },
    Lod { id: "overview", name: "Overview", description: "Icons and status.", max_zoom: 0.60 },
    Lod { id: "compact", name: "Compact", description: "Icon and name, plain ports.", max_zoom: 0.80 },
    Lod { id: "normal", name: "Normal", description: "Port abbreviations and controls.", max_zoom: 1.50 },
    Lod { id: "detail", name: "Detail", description: "Port names, current values and errors.", max_zoom: 2.75 },
    Lod { id: "micro", name: "Micro", description: "Full names, types, defaults and summaries.", max_zoom: f64::INFINITY },
];

const DAG_LOD_BAND_FLOOR_ZOOM: &[f64] = ui_styling::metrics::dag::LOD_BAND_FLOOR_ZOOM;

/// 📶️ Level of a zoom factor; a boundary belongs to the level above it.
pub fn dag_lod_index(zoom: f64) -> usize {
    DAG_LOD_BAND_FLOOR_ZOOM.iter().skip(1).filter(|boundary| zoom >= **boundary - 1e-9).count()
}

pub fn dag_lod_band_floor_zoom(lod_index: usize) -> f64 {
    canvas::lod::band_floor_zoom(DAG_LOD_BAND_FLOOR_ZOOM, lod_index, 0.05)
}
