//! 🥞️ One original bake retains its private compositor, raw pixels and publication until funded transfer.
use super::*;
use semio_s_artifact_raster_raster_io::{raster_bake_parent,raster_placed_under,raster_view_origin,RasterCompositeWork};
use semio_s_artifact_raster_raster_model::{RasterImagePayload,RasterImageContentHash,RasterImageContentEquality,RasterTransform,RasterBlendMode,layer_name,layer_blend_mode,layer_visible,raster_image_key,raster_id_bytes,write_raster_id};
use semio_framework_pixels::compositing::layers::RasterStackResult;
use semio_s_artifact_raster_raster_merge_set::{layer_at,MergeSet};
use semio_framework_value::{OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkPoll,RetirementPollExit,ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,retained_clone::RetainedCloneClose,work::RetainedWorkLedger};
use std::mem::{ManuallyDrop,size_of};

fn refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn business(value:&str,maximum:usize)->bool{let mut count=0;let mut text=false;for character in value.chars(){count+=1;if count>maximum{return false}text|=!character.is_whitespace();}text}
fn node_locked(node:&RasterLayerNode)->bool{match node{RasterLayerNode::Pixel{locked,..}|RasterLayerNode::Group{locked,..}|RasterLayerNode::Adjustment{locked,..}=>*locked}}
fn reference(node:&RasterLayerNode,slot:usize)->Option<&str>{if slot==0{match node{RasterLayerNode::Pixel{image_key,..}=>image_key.as_deref(),_=>None}}else{match node{RasterLayerNode::Pixel{mask,..}|RasterLayerNode::Group{mask,..}=>mask.as_ref().and_then(|mask|mask.image_key.as_deref()),_=>None}}}
fn copy(source:&str,target:&mut String,body:usize,work:&mut RetainedWorkLedger,actual:&mut Option<usize>)->Result<bool,ValueError>{if source.len()>semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES{return Err(refused("raster.bake-owned-field-budget"))}if !work.reserve_string(target,source.len(),actual).map_err(refused)?{return Ok(false)}let start=target.len();if start==source.len(){return Ok(true)}let mut end=(start+body.min(32768)).min(source.len());while end>start&&!source.is_char_boundary(end){end-=1}if end==start{work.require_absolute(RetirementDemand{copy_bytes:source[start..].chars().next().unwrap().len_utf8(),depth:1,..Default::default()});return Ok(false)}if !work.string_push(target,&source[start..end]).map_err(refused)?{return Ok(false)}Ok(end==source.len())}
fn compare(left:&str,right:&str,offset:&mut usize,body:usize,work:&mut RetainedWorkLedger)->Result<Option<bool>,ValueError>{if left.len()!=right.len(){return Ok(Some(false))}let count=(left.len()-*offset).min(body.min(32768)/2);if count==0&&*offset<left.len(){work.require_absolute(RetirementDemand{copy_bytes:2,depth:1,..Default::default()});return Ok(None)}if !work.copy_bytes(count*2){return Ok(None)}let equal=left.as_bytes()[*offset..*offset+count]==right.as_bytes()[*offset..*offset+count];*offset+=count;Ok(if !equal{Some(false)}else if *offset==left.len(){Some(true)}else{None})}

fn taken<'a>(set:Option<&MergeSet>,plan:&Plan,document:&'a RasterSnapshot,index:usize)->Result<&'a RasterLayerNode,ValueError>{match set{Some(set)=>set.removed.get(index).and_then(|path|layer_at(&document.layers,path)),None=>plan.roots(document)?.get(index)}.ok_or_else(||refused("raster.bake-selection-range-changed"))}

#[derive(semio_framework_value::RetireOwned)]
struct Plan{path:[usize;33],selected:[usize;33],depth:usize,selected_depth:usize,start:usize,count:usize,nodes:usize,offset:usize,slot:usize,asset:usize,selected_refs:[bool;64],outside_refs:[bool;64]}
impl Default for Plan{fn default()->Self{Self{path:[0;33],selected:[0;33],depth:0,selected_depth:0,start:0,count:0,nodes:0,offset:0,slot:0,asset:0,selected_refs:[false;64],outside_refs:[false;64]}}}
impl Plan{
    fn siblings<'a>(&self,document:&'a RasterSnapshot)->Result<&'a[RasterLayerNode],ValueError>{let mut layers=document.layers.as_slice();for depth in 0..self.depth{let Some(RasterLayerNode::Group{children,..})=layers.get(self.path[depth])else{return Err(refused("raster.bake-source-path-changed"))};layers=children;}Ok(layers)}
    fn roots<'a>(&self,document:&'a RasterSnapshot)->Result<&'a[RasterLayerNode],ValueError>{let mut layers=document.layers.as_slice();for depth in 0..self.selected_depth{let Some(RasterLayerNode::Group{children,..})=layers.get(self.selected[depth])else{return Err(refused("raster.bake-selection-path-changed"))};layers=children;}layers.get(self.start..self.start+self.count).ok_or_else(||refused("raster.bake-selection-range-changed"))}
    fn parent<'a>(&self,document:&'a RasterSnapshot)->Result<Option<&'a RasterLayerNode>,ValueError>{if self.selected_depth==0{return Ok(None)}let mut layers=document.layers.as_slice();for depth in 0..self.selected_depth{let node=layers.get(self.selected[depth]).ok_or_else(||refused("raster.bake-parent-path-changed"))?;if depth+1==self.selected_depth{return Ok(Some(node))}let RasterLayerNode::Group{children,..}=node else{return Err(refused("raster.bake-parent-path-changed"))};layers=children;}Err(refused("raster.bake-parent-path-changed"))}
    fn inside(&self)->bool{self.depth>=self.selected_depth&&self.path[..self.selected_depth]==self.selected[..self.selected_depth]&&(self.start..self.start+self.count).contains(&self.path[self.selected_depth])}
    fn next(&mut self,document:&RasterSnapshot)->Result<bool,ValueError>{let siblings=self.siblings(document)?;if self.path[self.depth]>=siblings.len(){if self.depth==0{return Ok(true)}self.depth-=1;self.path[self.depth]+=1;return Ok(false)}let layer=&siblings[self.path[self.depth]];if let RasterLayerNode::Group{children,..}=layer{if !children.is_empty(){if self.depth==32{return Err(refused("raster.bake-depth-budget"))}self.depth+=1;self.path[self.depth]=0;return Ok(false)}}self.path[self.depth]+=1;Ok(false)}
    fn reset(&mut self){self.path=[0;33];self.depth=0;self.nodes=0;self.slot=0;self.asset=0;self.offset=0;}
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Data{plan:Plan,raw:Option<RasterStackResult>,image:Option<SemioImageSnapshot>,payload:Option<RasterImagePayload>,layer:Option<RasterLayerNode>,boxed_layer:Option<Box<RasterLayerNode>>,mutations:Vec<RasterMutation>,pending_mutation:Option<RasterMutation>,scratch:String,key:String,parent:Option<String>,origin:[f64;2],width:u32,height:u32,digest:[u8;8],phase:u8,cursor:usize,destination:usize,reuse:bool,release:[bool;64],release_count:usize,set:Option<MergeSet>}
impl Default for Data{fn default()->Self{Self{plan:Plan::default(),raw:None,image:None,payload:None,layer:None,boxed_layer:None,mutations:Vec::new(),pending_mutation:None,scratch:String::new(),key:String::new(),parent:None,origin:[0.0;2],width:0,height:0,digest:[0;8],phase:0,cursor:0,destination:usize::MAX,reuse:false,release:[false;64],release_count:0,set:None}}}

pub struct LayerBakeOwner<const MERGE:bool>{default_name:&'static str,document:usize,command:usize,data:ManuallyDrop<Option<Data>>,preparing:ManuallyDrop<Option<RasterCompositeWork>>,hash:Option<RasterImageContentHash>,equality:Option<RasterImageContentEquality>,retirement:RetainedCloneClose,pending:RetirementDemand,closing:bool,failed:bool}
impl<const MERGE:bool>LayerBakeOwner<MERGE>{
    pub fn new(command:&RasterCommand,document:&RasterSnapshot,default_name:&'static str)->Result<Self,ValueError>{match(MERGE,command){(false,RasterCommand::FlattenLayers(command))if business(command.name.as_deref().unwrap_or(default_name),120)=>{},(true,RasterCommand::MergeDown(command))if business(&command.layer_id,128)=>{},_=>return Err(refused("raster.bake-command-invalid"))}if document.layers.len()>4096{return Err(refused("raster.bake-layer-budget"))}let mut data=Data::default();if !MERGE{data.plan.count=document.layers.len();data.phase=1;}Ok(Self{default_name,document:document as*const _ as usize,command:command as*const _ as usize,data:ManuallyDrop::new(Some(data)),preparing:ManuallyDrop::new(None),hash:None,equality:None,retirement:Default::default(),pending:RetirementDemand{depth:1,..Default::default()},closing:false,failed:false})}
    /// 🧲️ A merge of an admitted set of layers.
    pub fn over_selection(command:&RasterCommand,document:&RasterSnapshot,set:MergeSet)->Result<Self,ValueError>{
        if document.layers.len()>4096{return Err(refused("raster.bake-layer-budget"))}let depth=set.parent_path.len();if depth>32{return Err(refused("raster.bake-depth-budget"))}
        let count=if depth==0{document.layers.len()}else{match layer_at(&document.layers,&set.parent_path){Some(RasterLayerNode::Group{children,..})=>children.len(),_=>return Err(refused("raster.bake-selection-path-changed"))}};
        let mut data=Data::default();data.plan.selected[..depth].copy_from_slice(&set.parent_path);data.plan.selected_depth=depth;data.plan.count=count;data.phase=1;data.set=Some(set);data.plan.roots(document)?;
        Ok(Self{default_name:"",document:document as*const _ as usize,command:command as*const _ as usize,data:ManuallyDrop::new(Some(data)),preparing:ManuallyDrop::new(None),hash:None,equality:None,retirement:Default::default(),pending:RetirementDemand{depth:1,..Default::default()},closing:false,failed:false})
    }
    pub fn output_ready(&self)->bool{!self.closing&&!self.failed&&self.data.as_ref().is_some_and(|data|data.phase==60)}
    pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !(1..=32768).contains(&body)||self.closing||self.failed{return Err(refused("raster.bake-work-inactive"))}let data=self.data.as_ref().ok_or_else(||refused("raster.bake-owner-transferred"))?;match data.phase{2=>self.preparing.as_ref().unwrap().demands(body),4=>self.preparing.as_ref().unwrap().close_demands(body),11=>Ok(RasterImagePayload::owned_birth_demands()),_=>Ok(self.pending)}}
    pub(super) fn diagnostic_phase(&self)->u8{self.data.as_ref().map_or(u8::MAX,|data|data.phase)}
    pub fn minimum_work(&self)->u64{match self.data.as_ref().map(|data|data.phase){Some(11)=>1+RasterImagePayload::owned_birth_work(),Some(2|4)|None=>1,_=>2}}
    fn selected(&mut self,command:&RasterCommand,document:&RasterSnapshot,body:usize,work:&mut RetainedWorkLedger,child_work:&mut u128,actual:&mut Option<usize>)->Result<(),ValueError>{
        let data=self.data.as_mut().unwrap();
        match data.phase{
            0=>{let target=match command{RasterCommand::MergeDown(command)=>command.layer_id.as_str(),_=>return Err(refused("raster.bake-command-invalid"))};let siblings=data.plan.siblings(document)?;if data.plan.path[data.plan.depth]>=siblings.len(){if data.plan.next(document)?{return Err(refused("raster.merge-target-missing"))}return Ok(())}let node=&siblings[data.plan.path[data.plan.depth]];if let Some(equal)=compare(target,layer_node_id(node),&mut data.plan.offset,body,work)?{data.plan.offset=0;if equal{let index=data.plan.path[data.plan.depth];if index==0{return Err(refused("raster.merge-no-lower-layer"))}let pair=&siblings[index-1..=index];if pair.iter().any(|layer|!layer_visible(layer)||layer_blend_mode(layer)!=RasterBlendMode::Normal||matches!(layer,RasterLayerNode::Adjustment{..})){return Err(refused("raster.merge-backdrop-dependent"))}data.plan.selected=data.plan.path;data.plan.selected_depth=data.plan.depth;data.plan.start=index-1;data.plan.count=2;data.phase=1;}else{data.plan.nodes+=1;if data.plan.nodes>4096{return Err(refused("raster.bake-layer-budget"))}if data.plan.next(document)?{return Err(refused("raster.merge-target-missing"))}}}},
            1=>{let roots=data.plan.roots(document)?;let grid=MERGE.then(||raster_view_origin(document)).flatten();let composite=match data.set.as_ref(){Some(set)=>RasterCompositeWork::without(document,roots,&set.skipped)?,None=>RasterCompositeWork::from_layers(document,roots,true)?}.anchored(grid).under(raster_bake_parent(document,&data.plan.selected[..data.plan.selected_depth],roots));*self.preparing=Some(if MERGE{composite}else{composite.framed(&document.canvas)});data.phase=2;},
            3=>{let turn=self.preparing.as_mut().unwrap().take_result(work.child_grant());if let Some((result,progress))=turn.result?{work.consume_child(progress).map_err(refused)?;data.origin=result.origin;data.width=result.image.width;data.height=result.image.height;data.raw=Some(result);self.preparing.as_mut().unwrap().cancel();data.phase=4;if data.raw.as_ref().unwrap().empty{return Err(refused("raster.bake-no-visible-pixels"))}}},
            8=>{data.image=Some(SemioImageSnapshot{schema:String::new(),width:data.width,height:data.height,colorspace:semio_s_artifact_stdio_semio_image::schema::snapshot::SemioColorspace::Rgba,bit_depth:8,frames:Vec::new(),icc:None,metadata:Vec::new()});data.phase=9;},
            9=>{if copy("stdio.semio.image",&mut data.image.as_mut().unwrap().schema,body,work,actual)?{data.phase=10;}},
            10=>{let image=data.image.as_mut().unwrap();if !work.contiguous(&mut image.frames,1,actual).map_err(refused)?{return Ok(())}if !work.vec_slot(&mut image.frames).map_err(refused)?{return Ok(())}let raw=data.raw.as_mut().unwrap();let frame=semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageFrame{delay_ms:0,rgba8:std::mem::take(&mut raw.image.pixels)};if let Err((error,frame))=work.vec_push(&mut image.frames,frame){raw.image.pixels=frame.rgba8;return Err(refused(error))}data.raw=None;data.phase=11;},
            11=>{let demand=RasterImagePayload::owned_birth_demands();if !work.admits_absolute(demand){work.require_absolute(demand);return Ok(())}let image=data.image.take().unwrap();let turn=RasterImagePayload::from_owned(image,work.child_grant());*child_work=turn.work;match turn.result{Ok((payload,progress))=>{data.payload=Some(payload);work.consume_child(progress).map_err(refused)?;self.hash=Some(RasterImageContentHash::new());data.phase=12;},Err((error,image))=>{data.image=Some(image);return Err(error)}}},
            12=>{let bytes=body.min(work.remaining().maximum_copy_bytes).min(32768);if bytes==0{work.require_absolute(RetirementDemand{copy_bytes:1,depth:1,..Default::default()});return Ok(())}let progress=self.hash.as_mut().unwrap().advance(data.payload.as_ref().unwrap().image(),bytes).map_err(refused)?;if !work.copy_bytes(progress.processed_bytes){return Err(refused("raster.bake-hash-grant-changed"))}if progress.done{data.digest=self.hash.take().unwrap().finish().unwrap();data.phase=13;}},
            13=>{let demand=RetirementDemand{copy_bytes:22,capacity_bytes:22,depth:1,..Default::default()};if !work.admits_absolute(demand){work.require_absolute(demand);return Ok(())}data.key=raster_image_key(data.digest);work.consume_child(RetainedCloneProgress{copied_items:1,copied_bytes:data.key.len(),retained_capacity_bytes:data.key.capacity(),..Default::default()}).map_err(refused)?;data.cursor=0;data.phase=14;},
            14=>{if let Some((key,_))=document.assets.iter().nth(data.cursor){if key.len()==data.key.len()&&key==&data.key{data.destination=data.cursor;self.equality=Some(RasterImageContentEquality::new());data.phase=15;}else{data.cursor+=1;}}else{data.plan.reset();data.phase=20;}},
            15=>{let (_,child)=document.assets.iter().nth(data.destination).ok_or_else(||refused("raster.bake-destination-changed"))?;let image=child.local_owner::<SemioImageSnapshot>().ok_or_else(||refused("raster.bake-destination-owner"))?;let bytes=body.min(work.remaining().maximum_copy_bytes).min(32768);if bytes<2{work.require_absolute(RetirementDemand{copy_bytes:2,depth:1,..Default::default()});return Ok(())}let progress=self.equality.as_mut().unwrap().advance(data.payload.as_ref().unwrap().image(),&image,bytes).map_err(refused)?;if !work.copy_bytes(progress.processed_bytes){return Err(refused("raster.bake-destination-grant-changed"))}if progress.done{if !progress.equal{return Err(refused("raster.bake-destination-content-conflict"))}data.reuse=true;self.equality=None;data.plan.reset();data.phase=20;}},
            20=>{let siblings=data.plan.siblings(document)?;if data.plan.path[data.plan.depth]>=siblings.len(){if data.plan.next(document)?{data.cursor=0;data.phase=24;}return Ok(())}data.plan.nodes+=1;if data.plan.nodes>4096{return Err(refused("raster.bake-layer-budget"))}data.plan.slot=0;data.plan.asset=0;data.plan.offset=0;data.phase=21;},
            21=>{let siblings=data.plan.siblings(document)?;let node=&siblings[data.plan.path[data.plan.depth]];if data.plan.slot>=2{data.phase=23;}else if reference(node,data.plan.slot).is_some(){data.plan.asset=0;data.plan.offset=0;data.phase=22;}else{data.plan.slot+=1;}},
            22=>{let siblings=data.plan.siblings(document)?;let node=&siblings[data.plan.path[data.plan.depth]];let source=reference(node,data.plan.slot).unwrap();if let Some((key,_))=document.assets.iter().nth(data.plan.asset){if let Some(equal)=compare(source,key,&mut data.plan.offset,body,work)?{data.plan.offset=0;if equal{let inside=match data.set.as_ref(){Some(set)=>set.removed.iter().any(|path|data.plan.path[..=data.plan.depth].starts_with(path)),None=>data.plan.inside()};if inside{data.plan.selected_refs[data.plan.asset]=true;}else{data.plan.outside_refs[data.plan.asset]=true;}data.plan.slot+=1;data.phase=21;}else{data.plan.asset+=1;}}}else{data.plan.slot+=1;data.phase=21;}},
            23=>{if data.plan.next(document)?{data.cursor=0;data.phase=24;}else{data.phase=20;}},
            24=>{if data.cursor<document.assets.len(){let release=data.plan.selected_refs[data.cursor]&&!data.plan.outside_refs[data.cursor]&&data.cursor!=data.destination;data.release[data.cursor]=release;data.release_count+=usize::from(release);data.cursor+=1;}else{if !data.reuse&&document.assets.len()-data.release_count>=64{return Err(refused("raster.bake-asset-capacity"))}data.phase=25;}},
            25=>{let count=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())+data.release_count+usize::from(!data.reuse)+1;if work.contiguous(&mut data.mutations,count,actual).map_err(refused)?{data.cursor=0;data.phase=26;}},
            26=>{if data.cursor==data.set.as_ref().map_or(data.plan.count,|set|set.removed.len()){data.cursor=0;data.phase=28;}else{let node=taken(data.set.as_ref(),&data.plan,document,data.cursor)?;if copy(layer_node_id(node),&mut data.scratch,body,work,actual)?{data.phase=27;}}},
            27=>{if !work.vec_slot(&mut data.mutations).map_err(refused)?{return Ok(())}let mutation=RasterMutation::DeleteLayer(semio_s_artifact_raster_raster_mutations_layers::delete_layer::DeleteLayer{layer_id:std::mem::take(&mut data.scratch)});if let Err((error,mutation))=work.vec_push(&mut data.mutations,mutation){data.pending_mutation=Some(mutation);return Err(refused(error))}data.cursor+=1;data.phase=26;},
            28=>{if data.cursor==document.assets.len(){data.phase=31;}else if data.release[data.cursor]{let(key,_)=document.assets.iter().nth(data.cursor).unwrap();if copy(key,&mut data.scratch,body,work,actual)?{data.phase=29;}}else{data.cursor+=1;}},
            29=>{if !work.vec_slot(&mut data.mutations).map_err(refused)?{return Ok(())}let mutation=RasterMutation::RemoveLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset{asset_id:std::mem::take(&mut data.scratch)});if let Err((error,mutation))=work.vec_push(&mut data.mutations,mutation){data.pending_mutation=Some(mutation);return Err(refused(error))}data.cursor+=1;data.phase=28;},
            31=>{if data.reuse{data.phase=34;}else if copy(&data.key,&mut data.scratch,body,work,actual)?{data.phase=32;}},
            32=>{if !work.vec_slot(&mut data.mutations).map_err(refused)?{return Ok(())}let mutation=RasterMutation::AddLayerAsset(semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset{asset_id:std::mem::take(&mut data.scratch),asset:data.payload.take().unwrap()});if let Err((error,mutation))=work.vec_push(&mut data.mutations,mutation){data.pending_mutation=Some(mutation);return Err(refused(error))}data.phase=34;},
            34=>{let transform=raster_placed_under(raster_bake_parent(document,&data.plan.selected[..data.plan.selected_depth],data.plan.roots(document)?),[data.origin[0]+f64::from(data.width)/2.0,data.origin[1]+f64::from(data.height)/2.0]);data.layer=Some(RasterLayerNode::Pixel{id:String::new(),name:String::new(),visible:true,locked:false,clipping:false, alpha_locked: false,opacity:1.0,blend_mode:data.set.as_ref().map_or(RasterBlendMode::Normal,|set|set.blend),transform,mask:None,width:Some(data.width),height:Some(data.height),image_key:Some(String::new()), content: None, style: None});data.phase=35;},
            35=>{let RasterLayerNode::Pixel{id,..}=data.layer.as_mut().unwrap()else{unreachable!()};if MERGE{let last=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())-1;let top=taken(data.set.as_ref(),&data.plan,document,last)?;if copy(layer_node_id(top),id,body,work,actual)?{data.phase=36;}}else{let bytes=raster_id_bytes("layer").unwrap();if !work.reserve_string(id,bytes,actual).map_err(refused)?{return Ok(())}if !work.copy_bytes(bytes){return Ok(())}write_raster_id("layer",id).map_err(refused)?;data.phase=36;}},
            36=>{let name=match command{RasterCommand::FlattenLayers(command)=>command.name.as_deref().unwrap_or(self.default_name),_ if MERGE=>{let last=data.set.as_ref().map_or(data.plan.count,|set|set.removed.len())-1;layer_name(taken(data.set.as_ref(),&data.plan,document,last)?)},_=>return Err(refused("raster.bake-command-invalid"))};let RasterLayerNode::Pixel{name:target,..}=data.layer.as_mut().unwrap()else{unreachable!()};if copy(name,target,body,work,actual)?{data.phase=38;}},
            38=>{let RasterLayerNode::Pixel{image_key:Some(key),..}=data.layer.as_mut().unwrap()else{unreachable!()};if copy(&data.key,key,body,work,actual)?{data.phase=39;}},
            39=>{if let Some(parent)=data.plan.parent(document)?{if data.parent.is_none(){data.parent=Some(String::new());return Ok(())}if !copy(layer_node_id(parent),data.parent.as_mut().unwrap(),body,work,actual)?{return Ok(())}}data.phase=40;},
            40=>{let bytes=size_of::<RasterLayerNode>();let demand=RetirementDemand{capacity_bytes:bytes,depth:1,..Default::default()};if !work.admits_absolute(demand){work.require_absolute(demand);return Ok(())}let pointer=std::ptr::NonNull::new(unsafe{std::alloc::alloc(std::alloc::Layout::new::<RasterLayerNode>())}.cast::<RasterLayerNode>()).ok_or_else(||refused("raster.bake-layer-allocation"))?;let layer=data.layer.take().unwrap();data.boxed_layer=Some(unsafe{pointer.as_ptr().write(layer);Box::from_raw(pointer.as_ptr())});work.consume_child(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,..Default::default()}).map_err(refused)?;data.phase=41;},
            41=>{if !work.vec_slot(&mut data.mutations).map_err(refused)?{return Ok(())}let mutation=RasterMutation::CreateLayer(semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer{parent_id:data.parent.take(),index:data.set.as_ref().map_or(data.plan.start,|set|set.insert),layer:data.boxed_layer.take().unwrap()});if let Err((error,mutation))=work.vec_push(&mut data.mutations,mutation){data.pending_mutation=Some(mutation);return Err(refused(error))}data.phase=60;},
            60=>{},_=>return Err(refused("raster.bake-phase")),
        }Ok(())
    }
    pub fn advance(&mut self,command:&RasterCommand,document:&RasterSnapshot,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementOutcome{
        let grant=effect.grant();
        let no_progress=||RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0};
        let failure=|error:ValueError|RetainedWorkOutcome{result:Err(error.into()),work:0};
        let demand=match self.demands(body){Ok(demand)=>demand,Err(error)=>return failure(error)};
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return no_progress()}
        if self.document!=document as*const _ as usize||self.command!=command as*const _ as usize{self.failed=true;return failure(refused("raster.bake-source-revision-changed"))}
        let phase=self.data.as_ref().unwrap().phase;
        if phase==2{
            let turn=self.preparing.as_mut().unwrap().advance(document,body,effect);
            if turn.result.as_ref().is_ok_and(|step|matches!(step,RetainedCloneStep::Complete(_))){self.data.as_mut().unwrap().phase=3;}
            if turn.result.is_err(){self.failed=true;}
            return turn;
        }
        if phase==4{
            let poll=self.preparing.as_mut().unwrap().close_step(body,effect);
            if self.preparing.as_ref().unwrap().terminal_is_empty(){self.preparing.take();self.data.as_mut().unwrap().phase=8;}
            let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
            if turn.result.is_err(){self.failed=true;}
            return turn;
        }
        let remaining=match effect.remaining_work_units(){Ok(remaining)=>remaining,Err(error)=>return failure(error)};
        if remaining<self.minimum_work(){return no_progress()}
        let mut work=RetainedWorkLedger::new(grant);let mut child_work=0;
        let result=self.selected(command,document,body,&mut work,&mut child_work,effect.actual());
        if !work.blocked()&&work.receipt()==RetainedCloneProgress::default(){work.copy_bytes(0);}
        self.pending=work.next_demand();let progress=work.receipt();let cpu=work.actual_work()+child_work+1;
        let result=match result{
            Ok(())=>Ok(if self.output_ready(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)}),
            Err(error)=>{self.failed=true;Err(error.with_retained_progress(progress))}
        };
        let settled=match RetirementPollExit::pay(effect,cpu){
            Ok(())=>Ok(()),
            Err(_)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Raster bake exceeded its original work grant")),
        };
        semio_framework_value::settle_original_retirement_work(RetainedWorkOutcome{result,work:cpu},settled)
    }
    /// 🔀️ The mutations the finished bake will emit, so its caller can judge them before taking them.
    pub fn mutations(&self)->&[RasterMutation]{self.data.as_ref().map_or(&[][..],|data|data.mutations.as_slice())}
    pub fn take_emit(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Emit<RasterMutation,RasterConfigMutation>,RetainedCloneProgress)>>{if !self.output_ready(){return RetainedWorkOutcome{result:Ok(None),work:0}}if grant.maximum_items==0||grant.maximum_depth==0{return RetainedWorkOutcome{result:Ok(None),work:0}}let data=self.data.as_mut().unwrap();let emit=Emit::mutations(std::mem::take(&mut data.mutations));data.phase=61;RetainedWorkOutcome{result:Ok(Some((emit,RetainedCloneProgress{copied_items:1,..Default::default()}))),work:1}}
    pub fn cancel(&mut self){self.closing=true;if let Some(owner)=self.preparing.as_mut(){owner.cancel();}}
    pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(preparing)=self.preparing.as_ref(){return preparing.close_demands(body)}if self.hash.is_some()||self.equality.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()})}self.retirement.next_owner_demands::<Data>(self.data.is_some(),&None,body)}
    pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        if !self.closing{return RetirementPollExit::settle(effect,Err(refused("raster.bake-close-intent").into()))}
        if let Some(preparing)=self.preparing.as_mut(){
            let turn=preparing.close_step(body,effect);
            if preparing.terminal_is_empty(){self.preparing.take();}
            return turn;
        }
        if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            if self.hash.is_some()||self.equality.is_some(){
                let demand=self.close_demands(body)?;
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                self.hash=None;self.equality=None;
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))
            }
            Ok(self.retirement.begin_granted(&mut self.data,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))
        })();
        RetirementPollExit::settle(effect,result)
    }
    pub fn terminal_is_empty(&self)->bool{self.preparing.is_none()&&self.hash.is_none()&&self.equality.is_none()&&self.data.is_none()&&self.retirement.is_empty()}
}
impl<const MERGE:bool>Drop for LayerBakeOwner<MERGE>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"layer bake retains private owners until original funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data);ManuallyDrop::drop(&mut self.preparing)}}}}
