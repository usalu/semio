//! 🎨️ Pasted or dropped SVG documents become one clipboard packet, so they land side by side with fresh identities as one undo step. Up to `MAX_NODES` layers travel as one packet; larger pastes become one mutation per chunk of the same step.
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::{DrawingClipboard,DrawingClipboardAssets,MAX_DEPTH,MAX_NODES,SCHEMA};
use semio_s_artifact_draw_drawing_model::{layer_base,layer_base_mut,DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform,drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use std::collections::VecDeque;
pub const STEP_BUDGET:usize=16;
/// ↔️ The space between documents placed side by side, in drawing units.
pub const GAP:f64=16.0;
/// 🔎️ Whether clipboard text is an SVG document rather than ordinary prose.
pub fn is_svg(text:&str)->bool {let text=text.trim_start_matches(|ch:char|ch.is_whitespace()||ch=='\u{feff}');text.starts_with('<')&&(text.contains("<svg")||text.contains("<svg:svg"))}
fn count(node:&DrawingLayerNode)->usize {match node {DrawingLayerNode::Group(group)=>1+group.children.iter().map(count).sum::<usize>(),_=>1}}
fn moved(node:&mut DrawingLayerNode,matrix:[f64;6]) {
    let placed=semio_s_artifact_draw_drawing_geometry::multiply(matrix,drawing_transform_to_matrix(&layer_base(node).transform));
    layer_base_mut(node).transform=drawing_matrix_to_transform(placed);
}
fn lift(mut node:DrawingLayerNode,matrix:[f64;6],merged:&mut usize,leaves:&mut Vec<DrawingLayerNode>) {
    if let DrawingLayerNode::Group(group)=&node {
        *merged+=1;
        let inner=semio_s_artifact_draw_drawing_geometry::multiply(matrix,drawing_transform_to_matrix(&layer_base(&node).transform));
        for child in group.children.iter().cloned() {lift(child,inner,merged,leaves);}
    } else {moved(&mut node,matrix);leaves.push(node);}
}
/// 🪜️ Keeps every layer within `MAX_DEPTH`: groups that would nest deeper are merged into their parent, their transforms composed.
fn flatten(node:&mut DrawingLayerNode,depth:usize,merged:&mut usize) {
    let DrawingLayerNode::Group(group)=node else {return;};
    let children=group.children.iter().cloned().collect::<Vec<_>>();
    let mut next=Vec::with_capacity(children.len());
    for mut child in children {
        if depth+1<MAX_DEPTH {flatten(&mut child,depth+1,merged);next.push(child);}
        else if let DrawingLayerNode::Group(inner)=&child {
            let matrix=drawing_transform_to_matrix(&layer_base(&child).transform);
            *merged+=1;
            for leaf in inner.children.iter().cloned() {lift(leaf,matrix,merged,&mut next);}
        } else {next.push(child);}
    }
    group.children=next.into_iter().collect();
}
/// 📦️ Every document's roots placed left to right, with the count of merged groups and the size of the placed row.
fn row(documents:&[DrawingSnapshot])->(Vec<(usize,DrawingLayerNode)>,usize,[f64;2]) {
    let (mut roots,mut merged,mut at,mut height)=(Vec::new(),0,0.0,0.0_f64);
    for (index,document) in documents.iter().enumerate() {
        for mut node in document.layers.iter().cloned() {
            flatten(&mut node,1,&mut merged);
            moved(&mut node,[1.0,0.0,0.0,1.0,at,0.0]);
            roots.push((index,node));
        }
        at+=document.artboard.as_ref().map_or(0.0,|board|board.width)+GAP;
        height=height.max(document.artboard.as_ref().map_or(0.0,|board|board.height));
    }
    (roots,merged,[(at-GAP).max(0.0),height])
}
fn nothing()->semio_framework::Fault {semio_framework::Fault::from("drawing.clipboard.svg-empty")}
/// 🧱️ A paste too large for one packet: parents precede their children and every entry names its parent and position.
pub struct SvgBulk {pub layers:VecDeque<(Option<String>,usize,DrawingLayerNode)>,pub assets:VecDeque<(String,DrawingImageAsset)>,pub selected:VecDeque<String>,pub size:[f64;2]}
pub enum SvgPaste {Packet(DrawingClipboard),Bulk(Box<SvgBulk>)}
/// ✂️ Splits a group above `MAX_NODES` layers into its shell and its children; a masked group stays whole because its mask names a child.
fn split(parent:Option<String>,at:usize,mut node:DrawingLayerNode,layers:&mut VecDeque<(Option<String>,usize,DrawingLayerNode)>) {
    let large=count(&node)>MAX_NODES&&!layer_base(&node).attributes.compositing.as_ref().is_some_and(|compositing|compositing.mask.is_some());
    let id=layer_base(&node).id.to_string_owner();
    let children=match &mut node {
        DrawingLayerNode::Group(group) if large=>{let children=group.children.iter().cloned().collect::<Vec<_>>();group.children=std::iter::empty().collect();children}
        _=>Vec::new(),
    };
    layers.push_back((parent,at,node));
    for (index,child) in children.into_iter().enumerate() {split(Some(id.clone()),index,child,layers);}
}
/// 📦️ The pasted documents as one packet, or as chunks when they hold more layers than a packet carries; answers the merged group count.
pub fn plan(documents:&[DrawingSnapshot])->Result<(SvgPaste,usize),semio_framework::Fault> {
    let (roots,merged,size)=row(documents);
    let total=roots.iter().map(|(_,node)|count(node)).sum::<usize>();
    if total<=roots.len() {return Err(nothing());}
    if total>MAX_NODES {
        let mut layers=VecDeque::new();let mut selected=VecDeque::new();let mut assets=VecDeque::new();
        for (at,(index,node)) in roots.into_iter().enumerate() {
            selected.push_back(layer_base(&node).id.to_string_owner());
            let mut pending=vec![&node];
            while let Some(node)=pending.pop() {
                for key in semio_s_artifact_draw_drawing_model::layer_assets(node) {
                    let key=key.to_string_owner();
                    if let Some(asset)=documents[index].assets.get(key.as_str()) {if !assets.iter().any(|(held,_)|*held==key){assets.push_back((key,asset.clone()));}}
                }
                if let DrawingLayerNode::Group(group)=node {pending.extend(group.children.iter());}
            }
            split(None,at,node,&mut layers);
        }
        return Ok((SvgPaste::Bulk(Box::new(SvgBulk {layers,assets,selected,size})),merged));
    }
    let mut assets=DrawingClipboardAssets::default();
    for (index,node) in &roots {
        let mut pending=vec![node];
        while let Some(node)=pending.pop() {
            for key in semio_s_artifact_draw_drawing_model::layer_assets(node) {
                let key=key.to_string_owner();
                if let Some(asset)=documents[*index].assets.get(key.as_str()) {assets.insert(key,asset.clone());}
            }
            if let DrawingLayerNode::Group(group)=node {pending.extend(group.children.iter());}
        }
    }
    let selected=roots.iter().map(|(_,node)|layer_base(node).id.to_string_owner()).collect();
    Ok((SvgPaste::Packet(DrawingClipboard {schema:SCHEMA.into(),roots:roots.into_iter().map(|(_,node)|node).collect(),selected,assets}),merged))
}
/// 📣️ What one paste had to reshape, empty when nothing was merged.
pub fn merged_notice(merged:usize,german:bool)->String {
    if merged==0 {return String::new();}
    if german {format!("{merged} Gruppen tiefer als {MAX_DEPTH} Stufen wurden in ihre Elterngruppe übernommen; ihre Gruppeneffekte entfallen.")}
    else {format!("{merged} groups nested deeper than {MAX_DEPTH} levels were merged into their parent; their group effects are dropped.")}
}
