//! 📥️ An imported page as an addition to an existing drawing: one group clipped to the page, placed, with its assets; twin of `🟦️.ts`.
use semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform;
use semio_s_artifact_draw_drawing_model::compositing::{DrawingCompositing,DrawingMask,DrawingMaskMode};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingAttributes,DrawingGroupBody,DrawingImageAsset,DrawingLayerBase,DrawingLayerNode,DrawingPathBody,FillStyle,PathSegment};

/// ↘️ How far each further file of one gesture is shifted, so that none covers another exactly.
pub const PDF_CASCADE:f64=24.0;
const LAYER_BYTES:usize=1_024;
const SEGMENT_BYTES:usize=96;

/// 📍️ Where an inserted page goes: its group, position among the siblings, centre and number within one gesture.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PdfPlacement {pub parent:Option<String>,pub index:Option<usize>,pub centre:Option<[f64;2]>,pub step:usize}
/// 🧱️ One layer to create: its parent, its position and the node.
pub type PdfInsertLayer=(Option<String>,Option<usize>,DrawingLayerNode);
/// 📦️ The creations of one insert, in order, with the assets they need and the group to select.
#[derive(Clone,Debug,PartialEq)]
pub struct PdfInsert {pub layers:Vec<PdfInsertLayer>,pub assets:Vec<(String,DrawingImageAsset)>,pub selected:String}

fn base(id:&str,name:&str,matrix:[f64;6])->DrawingLayerBase {
    DrawingLayerBase {id:id.into(),name:name.into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(matrix),attributes:DrawingAttributes {fill_rule:FillRule::Nonzero,fill:None,stroke:None,compositing:None}}
}
/// ⚖️ About how many bytes a layer takes as an operation: a fixed share, and one per path segment or character.
fn weight(node:&DrawingLayerNode)->usize {
    LAYER_BYTES+match node {
        DrawingLayerNode::Group(group)=>group.children.iter().map(weight).sum(),
        DrawingLayerNode::Path(path)=>path.segments.len()*SEGMENT_BYTES,
        DrawingLayerNode::Text(text)=>text.content.to_string_owner().len(),
        _=>0,
    }
}
/// ✂️ A group above about `chunk` bytes travels as its shell, with its mask child, and then its other children.
fn split(parent:Option<String>,index:Option<usize>,node:DrawingLayerNode,chunk:usize,out:&mut Vec<PdfInsertLayer>) {
    let large=weight(&node)>chunk;
    match node {
        DrawingLayerNode::Group(mut group) if large=>{
            let kept=usize::from(group.base.attributes.compositing.as_ref().is_some_and(|compositing|compositing.mask.is_some()));
            let mut children=std::mem::take(&mut group.children).into_iter().collect::<Vec<_>>();
            let rest=children.split_off(kept.min(children.len()));
            group.children=children.into_iter().collect();
            let id=group.base.id.to_string_owner();
            out.push((parent,index,DrawingLayerNode::Group(group)));
            for (at,child) in rest.into_iter().enumerate() {split(Some(id.clone()),Some(kept+at),child,chunk,out);}
        }
        node=>out.push((parent,index,node)),
    }
}

/// 📄️ Wraps the imported `page`, whose ids start with `root`, into one group centred on the placement.
pub fn plan_pdf_insert(mut page:DrawingSnapshot,root:&str,placement:&PdfPlacement,chunk:usize)->PdfInsert {
    let [width,height]=page.artboard.as_ref().map_or([0.0,0.0],|board|[board.width,board.height]);
    let shift=placement.step as f64*PDF_CASCADE;
    let [x,y]=placement.centre.map_or([shift,shift],|[x,y]|[x-width/2.0+shift,y-height/2.0+shift]);
    let mut clip=base(&format!("{root}.clip"),"clip",[1.0,0.0,0.0,1.0,0.0,0.0]);
    clip.attributes.fill=Some(FillStyle::Solid {color:[0.0,0.0,0.0,1.0]});
    let outline=[PathSegment::Move {to:[0.0,0.0]},PathSegment::Line {to:[width,0.0]},PathSegment::Line {to:[width,height]},PathSegment::Line {to:[0.0,height]},PathSegment::Close];
    let name=page.title.as_ref().map_or_else(||"PDF".to_owned(),|title|title.to_string_owner());
    let mut group=base(root,&name,[1.0,0.0,0.0,1.0,x,y]);
    group.attributes.compositing=Some(DrawingCompositing {mask:Some(DrawingMask {mode:DrawingMaskMode::Clip,source:None}),blur:None,shadow:None});
    let mut children=vec![DrawingLayerNode::Path(DrawingPathBody {base:clip,segments:outline.into_iter().collect()})];
    children.extend(std::mem::take(&mut page.layers));
    let assets=std::mem::take(&mut page.assets).into_retained_entries().into_iter().map(|(key,asset)|(key.to_string_owner(),asset)).collect();
    let mut layers=Vec::new();
    split(placement.parent.clone(),placement.index,DrawingLayerNode::Group(DrawingGroupBody {base:group,isolation:false,children:children.into_iter().collect()}),chunk.max(1),&mut layers);
    PdfInsert {layers,assets,selected:root.to_owned()}
}

fn group_path<'a>(nodes:impl Iterator<Item=&'a DrawingLayerNode>,id:&str,locked:bool)->Option<bool> {
    for node in nodes {
        if let DrawingLayerNode::Group(group)=node {
            let locked=locked||group.base.locked;
            if group.base.id.to_string_owner()==id {return Some(!locked&&group.base.visible&&!group.base.attributes.compositing.as_ref().is_some_and(|compositing|compositing.mask.is_some()));}
            if let Some(found)=group_path(group.children.iter(),id,locked) {return Some(found);}
        }
    }
    None
}
/// 🎯️ The group an insert goes into: the named one while it is a group, else the root; with none named, the single selected group that is visible, unlocked and unmasked, else the root.
pub fn insertion_parent(document:&DrawingSnapshot,named:Option<&str>,selected:&[String])->Option<String> {
    if let Some(named)=named {return group_path(document.layers.iter(),named,false).map(|_|named.to_owned());}
    let [only]=selected else {return None;};
    (group_path(document.layers.iter(),only,false)==Some(true)).then(||only.clone())
}
