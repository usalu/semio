//! 🧵️ Reserved clipboard verbs retain the original read, progressive codecs and one atomic publication.
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::DrawingClipboard;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::MAX_BYTES;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::MAX_DEPTH;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::MAX_ID_BYTES;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::MAX_NODES;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::MAX_TASKS;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::SCHEMA;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::copy;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::decode;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::encode;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::invert;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::stack_prefers;
use semio_plugin::{ArtifactReservedToolJobRequest,ArtifactReservedToolInput,Emit,Effect,EphemeralEmit};
use semio_s_artifact_draw_drawing_host::outcome::DrawingJobTurn;
use semio_framework_job::{InteractiveJobCloseStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,StepContext};
use semio_framework_value::{
    DslValue, NativeEncodeContinuation, NativeEncodeControl, OriginalRetirementPoll, RetainedAllocationEffect,
    RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetireOwned, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneSource, RetainedCloneStep},
};
use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeDecodeContinuation};
use semio_framework_value::retirement::RetireOwned as RetireAuthority;
use semio_s_artifact_draw_drawing_read::deserializers::artifacts::svg::v1_1::any::document::{SvgImportJob,report::{svg_import_notice,SvgDropped}};
#[path="🎨️svg/🦀️.rs"]
mod svg;
use semio_s_artifact_draw_drawing_editor_interaction::DrawingApp;
type Clone<T>=semio_s_artifact_draw_drawing_host_arena::DrawingNativeCloneAuthority<T>;
type NativeText=semio_framework_value::paged::PagedUtf8<{usize::MAX}>;
type NativeRetired=semio_framework_value_persistent::list::PagedList<NativeText,{MAX_NODES*MAX_NODES+MAX_TASKS}>;
struct ClipboardScene<'a>{packet:&'a DrawingClipboard,selected:&'a[String]}
impl semio_s_artifact_draw_drawing_scene::preparation::DrawingSceneSource for ClipboardScene<'_>{
 fn root_count(&self)->usize{self.packet.roots.len()}
 fn root(&self,index:usize)->Option<&DrawingLayerNode>{self.packet.roots.get(index)}
 fn asset_count(&self)->usize{self.packet.assets.len()}
 fn asset_at(&self,index:usize)->Option<(&dyn semio_framework_value::paged::Utf8Text,&DrawingImageAsset)>{self.packet.assets.entry_at(index).map(|(key,value)|(key as &dyn semio_framework_value::paged::Utf8Text,value))}
 fn asset(&self,key:&str)->Option<&DrawingImageAsset>{self.packet.assets.get(key)}
 fn root_visible(&self,index:usize)->bool{self.packet.roots.get(index).is_some_and(|node|self.selected.iter().any(|id|layer_base(node).id==*id))}
}
use semio_s_artifact_draw_drawing_host_arena::DrawingLayerAddress;
use semio_s_artifact_draw_drawing_host_arena::DrawingLayerLocator;
use semio_s_artifact_draw_drawing_host_arena::DrawingLayerCloneWorkAuthority;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, layer_base, layer_base_mut};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentityKind;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_host::outcome::DrawingJobOutcomes;
use semio_s_artifact_draw_drawing_editor_interaction::clipboard::media_type;
use semio_framework::kernel::PasteAnchor;
use semio_framework::kernel::ClipboardFragment;
use semio_framework::kernel::PastePlacement;
#[path="📋️metadata/🦀️.rs"]
pub mod metadata;
struct TreeCursor{address:DrawingLayerAddress,children:[usize;MAX_DEPTH],base:usize,entered:bool,complete:bool,all_roots:bool}
impl TreeCursor{
    fn new(address:DrawingLayerAddress,all_roots:bool)->Self{Self{base:address.length,address,children:[0;MAX_DEPTH],entered:false,complete:false,all_roots}}
    fn step(&mut self,source:&DrawingSnapshot)->Result<Option<DrawingLayerAddress>,semio_framework::Fault>{self.step_with(source.layers.len(),|address|DrawingLayerLocator::node_at(source,address))}
    fn packet(&mut self,packet:&DrawingClipboard)->Result<Option<DrawingLayerAddress>,semio_framework::Fault>{self.step_with(packet.roots.len(),|address|packet_node(packet,address))}
    fn step_with<'a>(&mut self,root_count:usize,lookup:impl Fn(DrawingLayerAddress)->Option<&'a DrawingLayerNode>)->Result<Option<DrawingLayerAddress>,semio_framework::Fault>{
        if self.complete{return Ok(None);}if !self.entered{self.entered=true;return Ok(Some(self.address));}
        loop{
            let node=lookup(self.address).ok_or_else(||fault(refused()))?;
            let depth=self.address.length-1;
            if let DrawingLayerNode::Group(group)=node{let index=self.children[depth];if index<group.children.len(){if self.address.length==MAX_DEPTH{return Err(fault(refused()));}self.children[depth]+=1;self.address.indices[self.address.length]=index;self.address.length+=1;self.children[self.address.length-1]=0;return Ok(Some(self.address));}}
            if self.address.length>self.base{self.address.length-=1;continue;}
            if self.all_roots{let index=self.address.indices[0]+1;if index<root_count{self.address.indices[0]=index;self.children[0]=0;return Ok(Some(self.address));}}
            self.complete=true;return Ok(None);
        }
    }
}
const COPY_NATIVE_BYTES:usize=MAX_NODES*MAX_ID_BYTES*8+MAX_TASKS*size_of::<usize>()*MAX_DEPTH;
pub const MAX_NATIVE_BYTES:usize=COPY_NATIVE_BYTES*2+MAX_BYTES*size_of::<DslValue>()*2;
/// 📖️ Borrows the sealed snapshot through its original clone source; the field path keeps sibling workspace fields borrowable.
macro_rules! source_doc{($workspace:expr)=>{$workspace.source.as_ref().expect("Drawing clipboard seals its source before any read").borrow().get()}}
#[derive(RetireOwned)]
#[value(send_only)]
struct Workspace{source:Option<RetainedCloneSource<DrawingSnapshot,store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>>,unsealed:Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>,sealing:store::os_store::snapshot_read::SnapshotReadSourceStaging<DrawingSnapshot>,input:Option<ArtifactReservedToolInput>,input_captured:bool,packet:Option<DrawingClipboard>,encoder:Option<semio_framework_pack_json::JsonWriteCursor<encode::ClipboardJsonSource>>,parser:Option<semio_framework_pack_json::JsonGrammarCursor<DslValue>>,hydration:Option<decode::ClipboardHydration>,placement:Option<Box<semio_s_artifact_draw_drawing_scene_paint::placement::DrawingScenePlacementJob>>,text:String,buffer_admitted:usize,roots:Vec<String>,retired_ids:Vec<String>,selected:Vec<String>,assets:Vec<String>,mutations:Vec<DrawingMutation>,effects:Vec<Effect>,interaction_writes:Vec<semio_plugin::InteractionWrite>,interaction_targets:Vec<protocol::InteractionTarget>,fragment:Option<ClipboardFragment>,pending_asset:Option<(String,DrawingImageAsset)>,rejected_completion:Option<crate::completion::RejectedCompletion>,parent:Option<String>,addresses:metadata::Table<DrawingLayerAddress>,visited:metadata::Table<()>,removed:metadata::Table<()>,identities:metadata::Table<String>,asset_identities:metadata::Table<String>,cycle_active:metadata::Table<()>,cycle_done:metadata::Table<()>,cycle_stack:Vec<(DrawingLayerAddress,usize)>,pending_native:NativeText,rejected_native:Option<NativeText>,retired_native:NativeRetired,target:NativeText}
impl Workspace{
    /// 📤️ A source whose publication is half done can neither be read nor retired until its staging hands over the last fields.
    fn publishing_source(&self)->bool{self.source.as_ref().is_some_and(RetainedCloneSource::publication_pending)}
}
pub struct DrawingClipboardJob<A>{app:std::marker::PhantomData<fn()->A>,texts:Vec<String>,documents:Vec<DrawingSnapshot>,dropped:SvgDropped,svg:Option<Box<SvgImportJob>>,bulk:Option<Box<svg::SvgBulk>>,notice:String,owner:Option<Workspace>,retirement:RetainedCloneClose,outcomes:DrawingJobOutcomes,layer_clone:Option<Clone<DrawingLayerNode>>,asset_clone:Option<Clone<DrawingImageAsset>>,encoding:Option<NativeEncodeContinuation>,decoding:Option<NativeDecodeContinuation>,placement:PastePlacement,phase:u8,at:usize,closing:bool,complete:bool,locator:Option<DrawingLayerLocator>,footprint:Option<DrawingLayerCloneWorkAuthority>,source_root:Option<DrawingLayerAddress>,path:[usize;MAX_DEPTH],children:[usize;MAX_DEPTH],depth:usize,entered:bool,reference:usize,admitted_bytes:usize,normalize_other:usize,asset_append:usize,tree:Option<TreeCursor>,asset_search:usize,located_asset:Option<usize>,ordinal:usize,destination:[f64;6],inverse:[f64;6],offset:[f64;2],insertion:usize,scratch:[u8;MAX_ID_BYTES],material:[u8;MAX_ID_BYTES*2+64],mapped:[u8;76],order:Option<bool>,resume:u8,stacked:Option<DrawingLayerAddress>,stack:Option<usize>}
fn fault(error:impl std::fmt::Display)->semio_framework::Fault{semio_s_artifact_draw_drawing_model::drawing_fault(error)}
fn refused()->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"drawing.clipboard.invalid-drawing-clipboard-input")}
fn property<'a>(value:&'a mut DslValue,key:&str)->Option<&'a mut DslValue>{let DslValue::Object(entries)=value else{return None;};entries.iter_mut().find(|(name,_)|name==key).map(|(_,value)|value)}
fn world_at(source:&DrawingSnapshot,mut address:DrawingLayerAddress)->Result<[f64;6],semio_framework::Fault>{let mut matrix=[1.0,0.0,0.0,1.0,0.0,0.0];let length=address.length;for depth in 1..=length{address.length=depth;let node=DrawingLayerLocator::node_at(source,address).ok_or_else(||fault(refused()))?;matrix=semio_s_artifact_draw_drawing_geometry::multiply(matrix,semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&layer_base(node).transform));}if !matrix.iter().all(|value|value.is_finite()){return Err(fault(refused()));}Ok(matrix)}
fn packet_node(packet:&DrawingClipboard,address:DrawingLayerAddress)->Option<&DrawingLayerNode>{let mut node=packet.roots.get(address.indices[0])?;for index in &address.indices[1..address.length]{let DrawingLayerNode::Group(group)=node else{return None;};node=group.children.get(*index)?;}Some(node)}
fn packet_node_mut(packet:&mut DrawingClipboard,address:DrawingLayerAddress)->Option<&mut DrawingLayerNode>{let mut node=packet.roots.get_mut(address.indices[0])?;for index in &address.indices[1..address.length]{let DrawingLayerNode::Group(group)=node else{return None;};node=group.children.get_mut(*index)?;}Some(node)}
fn replace_native(target:&mut NativeText,text:&str,pending:&mut NativeText,rejected:&mut Option<NativeText>,retired:&mut NativeRetired,admitted:&mut usize,cx:&mut StepContext<'_>)->Result<(),semio_framework::Fault>{
    if text.is_empty()||text.len()>MAX_ID_BYTES||!pending.is_empty()||rejected.is_some(){return Err(fault(refused()));}
    let mut accepted=|_|!cx.is_cancelled();let mut control=NativeDecodeControl::new(MAX_NATIVE_BYTES.checked_sub(*admitted).ok_or_else(||fault(refused()))?,&mut accepted);
    let result=(||{while !retired.has_reserved_slot(){let bytes=retired.next_allocation_bytes().map_err(fault)?;control.charge(bytes).map_err(fault)?;retired.reserve_one_cold(bytes).map_err(|error|fault(error.refusal()))?;}
        let mut at=0;while at<text.len(){let mut end=(at+1024).min(text.len());while !text.is_char_boundary(end){end-=1;}pending.try_push_str_controlled(&text[at..end],&mut control).map_err(fault)?;at=end;}
        let original=std::mem::replace(target,std::mem::take(pending));retired.push_reserved(original).map_err(|original|{*rejected=Some(original);fault(refused())})?;Ok(())
    })();*admitted=(*admitted).checked_add(control.owned_bytes()).ok_or_else(||fault(refused()))?;result
}
fn identity_text<'a>(source:&semio_framework_value::paged::PagedUtf8<{usize::MAX}>,scratch:&'a mut[u8;MAX_ID_BYTES])->Result<&'a str,semio_framework::Fault>{if source.is_empty()||source.len()>MAX_ID_BYTES{return Err(fault(refused()));}let mut at=0;for chunk in source.chunks(){let end=at+chunk.len();if end>source.len(){return Err(fault(refused()));}scratch[at..end].copy_from_slice(chunk.as_bytes());at=end;}if at!=source.len(){return Err(fault(refused()));}std::str::from_utf8(&scratch[..at]).map_err(fault)}
struct FixedText<'a>{bytes:&'a mut[u8],at:usize}
impl std::fmt::Write for FixedText<'_>{fn write_str(&mut self,text:&str)->std::fmt::Result{let end=self.at.checked_add(text.len()).filter(|end|*end<=self.bytes.len()).ok_or(std::fmt::Error)?;self.bytes[self.at..end].copy_from_slice(text.as_bytes());self.at=end;Ok(())}}
fn fresh_identity<'a>(kind:DrawingIdentityKind,document:&NativeText,id:&str,ordinal:usize,material:&mut[u8;MAX_ID_BYTES*2+64],output:&'a mut[u8;76],cx:&mut StepContext<'_>)->Result<&'a str,semio_framework::Fault>{
 let mut callback=|_|!cx.is_cancelled();let mut control=NativeEncodeControl::new(0,&mut callback);
 semio_s_artifact_draw_drawing_io::text::identity::paste::prepare_paste_identity(kind,document,id,ordinal,material,output,&mut control).map_err(fault)
}

fn canonical_operation(value:&NativeText)->bool{value.len()<=16&&["union","difference","intersection","xor"].iter().any(|candidate|value==*candidate)}
fn initial_vec<T>(target:&mut Vec<T>,count:usize,admitted:&mut usize,cx:&mut StepContext<'_>)->Result<(),semio_framework::Fault>{if !target.is_empty()||target.capacity()!=0{return Err(fault(refused()));}let mut accepted=|_|!cx.is_cancelled();let mut control=NativeDecodeControl::new(MAX_NATIVE_BYTES.checked_sub(*admitted).ok_or_else(||fault(refused()))?,&mut accepted);let result=control.allocate_vec(count).map_err(fault);*admitted=(*admitted).checked_add(control.owned_bytes()).ok_or_else(||fault(refused()))?;*target=result?;Ok(())}
fn copy_identity(source:&str,admitted:&mut usize,cx:&mut StepContext<'_>)->Result<String,semio_framework::Fault>{if source.is_empty()||source.len()>MAX_ID_BYTES{return Err(fault(refused()));}let mut accepted=|_|!cx.is_cancelled();let mut control=NativeDecodeControl::new(MAX_NATIVE_BYTES.checked_sub(*admitted).ok_or_else(||fault(refused()))?,&mut accepted);let result=control.copy_text(source).map_err(fault);*admitted=(*admitted).checked_add(control.owned_bytes()).ok_or_else(||fault(refused()))?;result}
impl<A:DrawingApp> DrawingClipboardJob<A>{
    fn vacant()->Self{
        Self{app:std::marker::PhantomData,texts:Vec::new(),documents:Vec::new(),dropped:SvgDropped::new(),svg:None,bulk:None,notice:String::new(),owner:Some(Workspace{source:None,unsealed:None,sealing:Default::default(),input:None,input_captured:false,packet:None,encoder:None,parser:None,hydration:None,placement:None,text:String::new(),buffer_admitted:0,roots:Vec::new(),retired_ids:Vec::new(),selected:Vec::new(),assets:Vec::new(),mutations:Vec::new(),effects:Vec::new(),interaction_writes:Vec::new(),interaction_targets:Vec::new(),fragment:None,pending_asset:None,rejected_completion:None,parent:None,addresses:metadata::Table::new(),visited:metadata::Table::new(),removed:metadata::Table::new(),identities:metadata::Table::new(),asset_identities:metadata::Table::new(),cycle_active:metadata::Table::new(),cycle_done:metadata::Table::new(),cycle_stack:Vec::new(),pending_native:Default::default(),rejected_native:None,retired_native:Default::default(),target:Default::default()}),retirement:RetainedCloneClose::default(),outcomes:DrawingJobOutcomes::new(),layer_clone:None,asset_clone:None,encoding:None,decoding:None,placement:Default::default(),phase:0,at:0,closing:false,complete:false,locator:None,footprint:None,source_root:None,path:[0;MAX_DEPTH],children:[0;MAX_DEPTH],depth:0,entered:false,reference:0,admitted_bytes:0,normalize_other:0,asset_append:0,tree:None,asset_search:0,located_asset:None,ordinal:0,destination:[1.0,0.0,0.0,1.0,0.0,0.0],inverse:[1.0,0.0,0.0,1.0,0.0,0.0],offset:[0.0;2],insertion:0,scratch:[0;MAX_ID_BYTES],material:[0;MAX_ID_BYTES*2+64],mapped:[0;76],order:None,resume:0,stacked:None,stack:None}
    }
    fn prepare(&mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->Result<(),semio_framework::Fault>{
        let workspace=self.owner.as_mut().ok_or_else(||fault("Clipboard owner is closing"))?;
        if request.tool_id=="paste"{
            let Some(ArtifactReservedToolInput::Action{args:Some(args),..})=workspace.input.as_mut()else{return Err(fault(refused()));};
            self.placement.anchor=match args.get("anchor").and_then(DslValue::as_str){None|Some("original")=>PasteAnchor::Original,Some("middle")=>PasteAnchor::Middle,Some("centroid")=>PasteAnchor::Centroid,Some("bottomLeft")=>PasteAnchor::BottomLeft,Some("bottomRight")=>PasteAnchor::BottomRight,Some("topLeft")=>PasteAnchor::TopLeft,Some("topRight")=>PasteAnchor::TopRight,_=>return Err(fault(refused()))};
            self.order=match args.get("order").and_then(DslValue::as_str){None=>None,Some("front")=>Some(true),Some("behind")=>Some(false),_=>return Err(fault(refused()))};
            if let Some(value)=args.get("position"){let DslValue::Array(values)=value else{return Err(fault(refused()));};if values.len()!=3{return Err(fault(refused()));}let mut position=[0.0;3];for(index,value)in values.iter().enumerate(){position[index]=value.as_f64().filter(|value|value.is_finite()).ok_or_else(||fault(refused()))?;}self.placement.position=Some(position);}
            if let Some(parent)=property(args,"parentId"){let DslValue::String(parent)=parent else{return Err(fault(refused()));};if parent.len()>4096{return Err(fault(refused()));}workspace.parent=Some(std::mem::take(parent));}
            let fragment=property(args,"fragment").ok_or_else(||fault(refused()))?;
            if fragment.get("schema").and_then(DslValue::as_str)==Some("text.plain"){
                let Some(DslValue::String(text))=property(fragment,"dslText")else{return Err(fault(refused()));};
                if text.len()>MAX_BYTES{return Err(fault("drawing.clipboard.too-large"));}
                self.texts.push(std::mem::take(text));
                if let Some(DslValue::Array(more))=property(fragment,"dslTexts"){for value in more{let DslValue::String(text)=value else{return Err(fault(refused()));};self.texts.push(std::mem::take(text));}}
                if self.texts.len()>MAX_NODES||self.texts.iter().map(String::len).sum::<usize>()>MAX_BYTES{return Err(fault("drawing.clipboard.too-large"));}
                if !self.texts.iter().all(|text|svg::is_svg(text)){return Err(fault("drawing.clipboard.unsupported-drawing-clipboard-schema"));}
                self.phase=7;return Ok(());
            }
            if fragment.get("schema").and_then(DslValue::as_str)!=Some(SCHEMA){return Err(fault("drawing.clipboard.unsupported-drawing-clipboard-schema"));}
            let media=fragment.get("mediaType").ok_or_else(||fault(refused()))?;
            if media.get("class").and_then(DslValue::as_str)!=Some("twoD")||media.get("form").and_then(DslValue::as_str)!=Some("design"){return Err(fault("drawing.clipboard.incompatible-drawing-clipboard-media"));}
            let Some(DslValue::String(text))=property(fragment,"dslText")else{return Err(fault(refused()));};if text.len()>MAX_BYTES{return Err(fault("drawing.clipboard.too-large"));}workspace.text=std::mem::take(text);
            workspace.parser=Some(semio_framework_pack_json::JsonGrammarCursor::new(semio_framework_pack_json::JsonMemberPolicy::Reject));self.phase=5;
        }else{
            let Some(ArtifactReservedToolInput::Action{interaction,..})=workspace.input.as_ref()else{return Err(fault(refused()));};let selection=interaction.get().selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN).ok_or_else(||fault("drawing.clipboard.nothing-selected"))?;
            if selection.ids.len()>MAX_NODES{return Err(fault(refused()));}if selection.ids.is_empty(){return Err(fault("drawing.clipboard.nothing-selected"));}
            initial_vec(&mut workspace.roots,MAX_NODES,&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.assets,MAX_NODES,&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.selected,selection.ids.len(),&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.retired_ids,MAX_NODES*2,&mut workspace.buffer_admitted,cx)?;
            workspace.packet=Some(DrawingClipboard{schema:copy_identity(SCHEMA,&mut workspace.buffer_admitted,cx)?,roots:Vec::new(),selected:Vec::new(),assets:Default::default()});self.phase=12;self.at=0;
        }
        Ok(())
    }
    /// 🧬️ Seals the captured snapshot read as the original clone source before any layer or asset is copied; true while the seal is still owed.
    fn seal_source(&mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let workspace=self.owner.as_mut().ok_or_else(||ValueError::invariant("Clipboard owner is closing"))?;
        if workspace.source.is_some()&&workspace.sealing.terminal_is_empty(){return Ok(false);}
        if workspace.source.is_none()&&workspace.unsealed.is_none()&&workspace.sealing.terminal_is_empty(){
            let demand=store::os_store::snapshot_read::SnapshotRead::<DrawingSnapshot>::duplicate_original_demands();
            if cx.fuel_remaining()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(true);}
            let turn=request.snapshot_read.duplicate_original(&mut workspace.unsealed,cx.retained_grant());
            semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress),work:turn.work})?;return Ok(true);
        }
        if let Some(read)=workspace.unsealed.take(){
            if let Err((error,read))=workspace.sealing.begin(read){workspace.unsealed=Some(read);return Err(error.into());}
        }
        let grant=cx.retained_grant();
        let demand=workspace.sealing.next_demand()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(true);}
        let mut turn = None;
        let settlement = cx.with_original_effect(grant, |_, effect| {
            turn = Some(workspace.sealing.step(&mut workspace.source, effect));
        });
        let received = turn.map(|turn| semio_framework_job::receive_original_retained_work(cx, turn));
        match (received, settlement) {
            (Some(Err(mut failure)), Err(refusal)) => {
                if failure.context_refusal.is_none() {
                    failure.context_refusal = Some(refusal);
                }
                return Err(failure);
            }
            (Some(Err(failure)), _) => return Err(failure),
            (_, Err(refusal)) => return Err(refusal.into()),
            _ => {}
        }
        Ok(true)
    }
    fn advance(&mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->Result<bool,semio_framework::Fault>{
        if self.phase==0{self.prepare(request,cx)?;if self.order.is_some()&&self.owner.as_ref().is_some_and(|owner|owner.parent.is_none()){self.resume=self.phase;self.phase=28;}return Ok(false);}
        let workspace=self.owner.as_mut().ok_or_else(||fault("Clipboard owner is closing"))?;
        match self.phase{
            1=>{
                cx.set_stage("clipboard-dependencies");
                if self.at==workspace.roots.len(){self.phase=10;self.at=0;self.normalize_other=0;return Ok(false);}
                if self.source_root.is_none(){
                    if self.locator.is_none(){replace_native(&mut workspace.target,&workspace.roots[self.at],&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;self.locator=Some(DrawingLayerLocator::new());}
                    let locator=self.locator.as_mut().unwrap();if !locator.step(source_doc!(workspace),&workspace.target,cx).map_err(fault)?{return Ok(false);}let address=locator.found().ok_or_else(||fault(refused()))?;workspace.addresses.insert(&workspace.roots[self.at],address)?;self.source_root=Some(address);self.locator=None;self.depth=0;self.entered=false;self.children=[0;MAX_DEPTH];return Ok(false);
                }
                let mut address=self.source_root.unwrap();if address.length+self.depth>MAX_DEPTH{return Err(fault(refused()));}address.indices[address.length..address.length+self.depth].copy_from_slice(&self.path[..self.depth]);address.length+=self.depth;
                let node=DrawingLayerLocator::node_at(source_doc!(workspace),address).ok_or_else(||fault(refused()))?;
                if !self.entered{
                    let id=&layer_base(node).id;let id=identity_text(id,&mut self.scratch)?;if workspace.visited.insert_key(&id)?&&workspace.visited.len()>MAX_NODES{return Err(fault(refused()));}
                    for asset in semio_s_artifact_draw_drawing_model::layer_assets(node){let id=identity_text(asset,&mut self.scratch)?;if !workspace.assets.iter().any(|value|value==id){if workspace.assets.len()==MAX_NODES{return Err(fault(refused()));}workspace.assets.push(copy_identity(id,&mut workspace.buffer_admitted,cx)?);}}
                    self.entered=true;self.reference=0;self.children[self.depth]=0;return Ok(false);
                }else if let DrawingLayerNode::Boolean(boolean)=node{
                    if boolean.children.len()>MAX_NODES{return Err(fault(refused()));}if let Some(id)=boolean.children.get(self.reference){let id=identity_text(id,&mut self.scratch)?;if !workspace.roots.iter().any(|value|value==id){if workspace.roots.len()==MAX_NODES{return Err(fault(refused()));}workspace.roots.push(copy_identity(id,&mut workspace.buffer_admitted,cx)?);}self.reference+=1;return Ok(false);}
                }
                if let DrawingLayerNode::Group(group)=node{let index=self.children[self.depth];if index<group.children.len(){if address.length==MAX_DEPTH{return Err(fault(refused()));}self.children[self.depth]+=1;self.path[self.depth]=index;self.depth+=1;self.entered=false;return Ok(false);}}
                if self.depth==0{self.at+=1;self.source_root=None;self.entered=false;}else{self.depth-=1;self.entered=true;}
            },
            2=>{
                cx.set_stage("clipboard-layer-copy");
                if self.at==workspace.roots.len(){self.phase=3;self.at=0;return Ok(false);}
                let id=&workspace.roots[self.at];let address=workspace.addresses[id];DrawingLayerLocator::node_at(source_doc!(workspace),address).ok_or_else(||fault(refused()))?;let source_ref=workspace.source.as_ref().unwrap().borrow().project(1,move|snapshot|DrawingLayerLocator::node_at(snapshot,address).expect("sealed clipboard layer remains addressable"));let source=source_ref.get();
                if self.layer_clone.is_none(){let footprint=self.footprint.get_or_insert_with(DrawingLayerCloneWorkAuthority::new);if !footprint.step(source,cx).map_err(fault)?{return Ok(false);}let totals=footprint.totals().ok_or_else(||fault(refused()))?;self.admitted_bytes=self.admitted_bytes.checked_add(totals.bytes).filter(|bytes|*bytes<=COPY_NATIVE_BYTES).ok_or_else(||fault(refused()))?;self.footprint=None;self.layer_clone=Some(Clone::new());}
                let copier=self.layer_clone.get_or_insert_with(Clone::new);if !copier.step(source_ref,cx).map_err(fault)?{return Ok(false);}
                let mut node=copier.take().ok_or_else(||fault(refused()))?;
                let mut matrix=world_at(source_doc!(workspace),address)?;
                if matches!(node,DrawingLayerNode::Boolean(_)){let parent=if address.length>1{world_at(source_doc!(workspace),DrawingLayerAddress{length:address.length-1,..address})?}else{[1.0,0.0,0.0,1.0,0.0,0.0]};matrix=semio_s_artifact_draw_drawing_geometry::multiply(matrix,invert(parent).map_err(fault)?);}
                layer_base_mut(&mut node).transform=semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(matrix);workspace.packet.as_mut().unwrap().roots.push(node);self.layer_clone=None;self.at+=1;
            },
            3=>{
                cx.set_stage("clipboard-asset-copy");
                if self.at==workspace.assets.len(){let packet=workspace.packet.take().unwrap();workspace.encoder=Some(semio_framework_pack_json::JsonWriteCursor::new(encode::ClipboardJsonSource{packet}));self.phase=4;return Ok(false);}
                let id=&workspace.assets[self.at];if self.located_asset.is_none(){let Some((key,_))=source_doc!(workspace).assets.entry_at(self.asset_search)else{return Err(fault("drawing.clipboard.copied-image-asset-no-longer-exists"));};let index=self.asset_search;self.asset_search+=1;if key.len()==id.len()&&key==id.as_str(){self.located_asset=Some(index);}return Ok(false);}let located=self.located_asset.unwrap();source_doc!(workspace).assets.entry_at(located).ok_or_else(||fault(refused()))?;let asset_ref=workspace.source.as_ref().unwrap().borrow().project(2,move|snapshot|snapshot.assets.entry_at(located).expect("sealed clipboard asset remains addressable").1);let asset=asset_ref.get();if self.asset_clone.is_none(){self.admitted_bytes=self.admitted_bytes.checked_add(asset.bytes().len()).and_then(|bytes|bytes.checked_add(size_of::<DrawingImageAsset>()+id.len())).filter(|bytes|*bytes<=COPY_NATIVE_BYTES).ok_or_else(||fault(refused()))?;}
                if workspace.pending_asset.is_none(){let copier=self.asset_clone.get_or_insert_with(Clone::new);if !copier.step(asset_ref,cx).map_err(fault)?{return Ok(false);}let key=copy_identity(id,&mut workspace.buffer_admitted,cx)?;let asset=copier.take().ok_or_else(||fault(refused()))?;workspace.pending_asset=Some((key,asset));}let mut accepted=|_|!cx.is_cancelled();let mut control=NativeDecodeControl::new(MAX_NATIVE_BYTES.checked_sub(workspace.buffer_admitted).ok_or_else(||fault(refused()))?,&mut accepted);let result=workspace.packet.as_mut().unwrap().assets.append_candidate_step(&mut workspace.pending_asset,&mut self.asset_append,&mut control);workspace.buffer_admitted=workspace.buffer_admitted.checked_add(control.owned_bytes()).ok_or_else(||fault(refused()))?;if !result.map_err(fault)?{return Ok(false);}self.asset_clone=None;self.asset_search=0;self.located_asset=None;self.at+=1;
            },
            4=>{
                cx.set_stage("clipboard-encode");let grant=cx.retained_grant();let mut accepted=|_|!cx.is_cancelled();
                let mut control=match self.encoding.take(){
                    Some(receipt)=>NativeEncodeControl::resume(receipt,&mut accepted).map_err(|(error,original)|{self.encoding=Some(original);fault(error)})?,
                    None=>NativeEncodeControl::new(MAX_BYTES,&mut accepted),
                };
                let output=workspace.encoder.as_mut().unwrap().step(32,&mut control,grant);
                self.encoding=Some(control.pause().map_err(|(error,_)|fault(error))?);
                if let Some(output)=output.map_err(fault)?{workspace.text=output;self.phase=if request.tool_id=="cut"{20}else{8};self.at=0;}
            },
            5=>{
                cx.set_stage("clipboard-parse");
                let mut receipt=None;
                let invocation=cx.with_original_effect(cx.retained_grant(),|cx,effect|->Result<bool,semio_framework::Fault>{
                    let mut accepted=|_|!cx.is_cancelled();
                    let mut control=match self.decoding.take(){
                        Some(original)=>NativeDecodeControl::resume(original,&mut accepted).map_err(|(error,original)|{self.decoding=Some(original);fault(error)})?,
                        None=>NativeDecodeControl::new(MAX_NATIVE_BYTES,&mut accepted),
                    };
                    let parser=workspace.parser.as_mut().unwrap();
                    let units=effect.remaining_work_units().map_err(fault)?.min(32) as usize;
                    let parsed=parser.step(&workspace.text,units,&mut control,effect);
                    receipt=Some((parser.normal_step_progress(),effect.performed_work()));
                    let result=parsed.map(|value|{
                        if let Some(value)=value{workspace.hydration=Some(decode::ClipboardHydration::new(value));true}else{false}
                    });
                    self.decoding=Some(control.pause().map_err(|(error,_)|fault(error))?);
                    result.map_err(fault)
                });
                if let Some((physical,work))=receipt{
                    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                    cx.consume_retained(physical).map_err(fault)?;
                }
                if let Some((done,_))=invocation.map_err(fault)?{if done?{self.phase=6;}}
                return Ok(false);
            },
            6=>{
                cx.set_stage("clipboard-hydrate");
                let mut accepted=|_|!cx.is_cancelled();
                let original=self.decoding.take().ok_or_else(||fault(refused()))?;
                let mut control=NativeDecodeControl::resume(original,&mut accepted).map_err(|(error,original)|{self.decoding=Some(original);fault(error)})?;
                let done=workspace.hydration.as_mut().unwrap().step(&mut control);
                self.decoding=Some(control.pause().map_err(|(error,_)|fault(error))?);
                if done.map_err(fault)?{
                    let packet=&mut workspace.hydration.as_mut().unwrap().packet;
                    workspace.packet=Some(std::mem::replace(packet,DrawingClipboard{schema:String::new(),roots:Vec::new(),selected:Vec::new(),assets:Default::default()}));
                    self.phase=29;
                }
            },
            7=>{
                cx.set_stage("clipboard-svg");
                let index=self.documents.len();
                let Some(job)=self.svg.as_mut()else{let base={use std::fmt::Write;let mut base=format!("{:.64}",request.authoring_seed);for byte in request.canonical_base_revision{write!(&mut base,"{byte:02x}").map_err(fault)?;}base};let root=fresh_identity(DrawingIdentityKind::Layer,&source_doc!(workspace).id,&base,index,&mut self.material,&mut self.mapped,cx)?.to_owned();self.svg=Some(Box::new(SvgImportJob::rooted(&self.texts[index],"paste",&root).map_err(fault)?));return Ok(false);};
                if !job.step(svg::STEP_BUDGET).map_err(fault)?.done{return Ok(false);}
                for(kind,count)in job.dropped(){*self.dropped.entry(*kind).or_insert(0)+=count;}
                self.documents.push(job.take().map_err(fault)?);self.svg=None;
                if self.documents.len()<self.texts.len(){return Ok(false);}
                let german=request.ui_axes.is_some_and(|(locale,_)|locale==semio_ui_locale::Locale::De);
                let(paste,merged)=svg::plan(&self.documents)?;
                self.notice=[svg_import_notice(&self.dropped,german),svg::merged_notice(merged,german)].into_iter().filter(|part|!part.is_empty()).collect::<Vec<_>>().join(" ");
                self.documents.clear();self.texts.clear();
                match paste{svg::SvgPaste::Packet(packet)=>workspace.packet=Some(packet),svg::SvgPaste::Bulk(bulk)=>self.bulk=Some(bulk)}
                self.phase=29;
            },
            8=>{self.phase=37;self.at=0;}
            37=>{
                cx.set_stage("clipboard-publication-admission");
                if request.tool_id!="paste"{initial_vec(&mut workspace.effects,1,&mut workspace.buffer_admitted,cx)?;workspace.fragment=Some(ClipboardFragment{schema:String::new(),media_type:media_type(),dsl_text:String::new(),pack_bytes:None,source_app:String::new(),label:String::new()});}
                if request.tool_id=="paste"&&!self.notice.is_empty(){initial_vec(&mut workspace.effects,1,&mut workspace.buffer_admitted,cx)?;}
                if request.tool_id!="copy"{initial_vec(&mut workspace.interaction_writes,1,&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.interaction_targets,if request.tool_id=="paste"{workspace.selected.len()}else{0},&mut workspace.buffer_admitted,cx)?;}
                self.phase=38;self.at=0;
            },
            38=>{
                cx.set_stage("clipboard-publication-metadata");
                if let Some(fragment)=workspace.fragment.as_mut(){match self.at{0=>fragment.schema=copy_identity(SCHEMA,&mut workspace.buffer_admitted,cx)?,1=>fragment.source_app=copy_identity(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_PLAY_CONTROLLER_ID,&mut workspace.buffer_admitted,cx)?,2=>{use std::fmt::Write;let mut text=FixedText{bytes:&mut self.material,at:0};write!(&mut text,"{} layers / Ebenen",workspace.selected.len()).map_err(fault)?;let label=std::str::from_utf8(&text.bytes[..text.at]).map_err(fault)?;fragment.label=copy_identity(label,&mut workspace.buffer_admitted,cx)?;},_=>{fragment.dsl_text=std::mem::take(&mut workspace.text);workspace.effects.push(Effect::ClipboardWrite{fragment:workspace.fragment.take().unwrap()});self.phase=39;self.at=0;return Ok(false);}}self.at+=1;}else{self.phase=39;self.at=0;}
            },
            39=>{
                cx.set_stage("clipboard-selection-publication");
                if request.tool_id=="paste"&&self.at<workspace.selected.len(){let granularity=copy_identity(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_GRANULARITY,&mut workspace.buffer_admitted,cx)?;let id=std::mem::take(&mut workspace.selected[self.at]);workspace.interaction_targets.push(protocol::InteractionTarget{granularity,id});self.at+=1;return Ok(false);}
                if request.tool_id!="copy"{let domain=copy_identity(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN,&mut workspace.buffer_admitted,cx)?;workspace.interaction_writes.push(semio_plugin::InteractionWrite{domain,targets:std::mem::take(&mut workspace.interaction_targets),merge:protocol::MergeMode::Replace});}if !self.notice.is_empty(){workspace.effects.push(Effect::Notify{message:std::mem::take(&mut self.notice)});}return Ok(true);
            },
            28=>{
                cx.set_stage("clipboard-stack");
                let front=self.order==Some(true);
                let next=if source_doc!(workspace).layers.is_empty(){None}else{self.tree.get_or_insert_with(||TreeCursor::new(DrawingLayerAddress{length:1,indices:[0;64]},true)).step(source_doc!(workspace))?};
                if let Some(address)=next{
                    let node=DrawingLayerLocator::node_at(source_doc!(workspace),address).ok_or_else(||fault(refused()))?;
                    let Some(ArtifactReservedToolInput::Action{interaction,..})=workspace.input.as_ref()else{return Err(fault(refused()));};
                    let id=identity_text(&layer_base(node).id,&mut self.scratch)?;
                    if interaction.get().selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN).is_some_and(|selection|selection.ids.iter().any(|selected|selected==id))&&stack_prefers(self.stacked.as_ref().map(|best|&best.indices[..best.length]),&address.indices[..address.length],front){self.stacked=Some(address);}
                    return Ok(false);
                }
                self.tree=None;
                if let Some(address)=self.stacked.take(){
                    self.stack=Some(address.indices[address.length-1]+usize::from(front));
                    if address.length>1{let group=DrawingLayerLocator::node_at(source_doc!(workspace),DrawingLayerAddress{length:address.length-1,..address}).ok_or_else(||fault(refused()))?;let id=identity_text(&layer_base(group).id,&mut self.scratch)?;workspace.parent=Some(copy_identity(id,&mut workspace.buffer_admitted,cx)?);}
                }else{self.stack=(!front).then_some(0);}
                self.phase=self.resume;
            },
            29=>{
                cx.set_stage("clipboard-destination");
                if source_doc!(workspace).id.len()>MAX_ID_BYTES{return Err(fault(refused()));}
                if let Some(parent)=workspace.parent.as_ref(){
                    if self.locator.is_none(){replace_native(&mut workspace.target,parent,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;self.locator=Some(DrawingLayerLocator::new());}
                    let locator=self.locator.as_mut().unwrap();if !locator.step(source_doc!(workspace),&workspace.target,cx).map_err(fault)?{return Ok(false);}
                    let address=locator.found().ok_or_else(||fault("drawing.clipboard.paste-target-gone"))?;
                    let Some(DrawingLayerNode::Group(group))=DrawingLayerLocator::node_at(source_doc!(workspace),address)else{return Err(fault("drawing.clipboard.paste-target-kind"));};
                    self.insertion=group.children.len();
                    for depth in 1..=address.length{let node=DrawingLayerLocator::node_at(source_doc!(workspace),DrawingLayerAddress{length:depth,..address}).ok_or_else(||fault(refused()))?;if layer_base(node).locked{return Err(fault("drawing.clipboard.paste-target-locked"));}}
                    self.destination=world_at(source_doc!(workspace),address)?;self.inverse=invert(self.destination).map_err(fault)?;self.locator=None;
                }else{self.insertion=source_doc!(workspace).layers.len();}
                if let Some(index)=self.stack{self.insertion=index;}
                {let before=semio_s_artifact_draw_drawing_model::limits::DrawingSize::of(source_doc!(workspace));let top=workspace.parent.is_none();let mut grown=before;
                if let Some(bulk)=self.bulk.as_ref(){for(parent,_,node)in bulk.layers.iter(){grown.enter(node,top&&parent.is_none());}grown.assets+=bulk.assets.len();}else{let packet=workspace.packet.as_ref().ok_or_else(||fault(refused()))?;for node in packet.roots.iter(){grown.enter(node,top);}grown.assets+=packet.assets.len();}
                before.admit(grown)?;}
                if let Some(bulk)=self.bulk.as_ref(){initial_vec(&mut workspace.selected,bulk.selected.len(),&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.mutations,bulk.assets.len()+bulk.layers.len(),&mut workspace.buffer_admitted,cx)?;self.phase=41;return Ok(false);}
                let packet=workspace.packet.as_ref().unwrap();if packet.schema!=SCHEMA||packet.roots.is_empty()||packet.roots.len()>MAX_NODES||packet.selected.is_empty()||packet.selected.len()>MAX_NODES||packet.assets.len()>MAX_NODES{return Err(fault(refused()));}
                initial_vec(&mut workspace.roots,MAX_NODES,&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.selected,packet.selected.len(),&mut workspace.buffer_admitted,cx)?;initial_vec(&mut workspace.mutations,packet.assets.len()+packet.roots.len(),&mut workspace.buffer_admitted,cx)?;
                self.tree=Some(TreeCursor::new(DrawingLayerAddress{length:1,indices:[0;64]},true));self.phase=30;self.at=0;
            },
            30=>{
                cx.set_stage("clipboard-identities");
                let packet=workspace.packet.as_ref().unwrap();
                let Some(address)=self.tree.as_mut().unwrap().packet(packet)?else{self.tree=None;initial_vec(&mut workspace.cycle_stack,workspace.roots.len(),&mut workspace.buffer_admitted,cx)?;self.phase=40;self.at=0;return Ok(false);};
                let node=packet_node(packet,address).ok_or_else(||fault(refused()))?;let base=layer_base(node);
                if base.id.is_empty()||base.id.len()>MAX_ID_BYTES||workspace.roots.len()==MAX_NODES||!semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform).iter().all(|value|value.is_finite()){return Err(fault(refused()));}
                let id=identity_text(&base.id,&mut self.scratch)?;if workspace.addresses.contains_key(&id){return Err(fault("drawing.clipboard.clipboard-identities-must-be-unique"));}workspace.addresses.insert(&id,address)?;workspace.roots.push(copy_identity(id,&mut workspace.buffer_admitted,cx)?);
            },
            31=>{
                cx.set_stage("clipboard-fresh-identities");
                if self.at==workspace.roots.len(){self.phase=33;self.at=0;self.ordinal=0;return Ok(false);}
                let id=&workspace.roots[self.at];
                if self.locator.is_none(){let mapped=fresh_identity(DrawingIdentityKind::Layer,&source_doc!(workspace).id,id,self.ordinal,&mut self.material,&mut self.mapped,cx)?;if workspace.removed.contains(mapped){self.ordinal=self.ordinal.checked_add(1).ok_or_else(||fault(refused()))?;return Ok(false);}replace_native(&mut workspace.target,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;self.locator=Some(DrawingLayerLocator::new());}
                let locator=self.locator.as_mut().unwrap();if !locator.step(source_doc!(workspace),&workspace.target,cx).map_err(fault)?{return Ok(false);}
                if locator.found().is_some(){self.ordinal=self.ordinal.checked_add(1).ok_or_else(||fault(refused()))?;self.locator=None;return Ok(false);}
                let mapped=identity_text(&workspace.target,&mut self.scratch)?;workspace.removed.insert_key(&mapped)?;workspace.identities.insert_text(id,&mapped)?;self.locator=None;self.ordinal=0;self.at+=1;
            },
            40=>{
                cx.set_stage("clipboard-reference-validation");
                let packet=workspace.packet.as_ref().unwrap();
                if workspace.cycle_stack.is_empty(){if self.at==workspace.roots.len(){self.phase=31;self.at=0;return Ok(false);}let id=&workspace.roots[self.at];self.at+=1;if workspace.cycle_done.contains(id){return Ok(false);}workspace.cycle_active.insert_key(id)?;workspace.cycle_stack.push((workspace.addresses[id],0));return Ok(false);}
                let (address,edge)=*workspace.cycle_stack.last().unwrap();let node=packet_node(packet,address).ok_or_else(||fault(refused()))?;
                let next=match node{DrawingLayerNode::Group(group)=>{if address.length==MAX_DEPTH&&!group.children.is_empty(){return Err(fault(refused()));}group.children.get(edge).map(|_|{let mut next=address;next.indices[next.length]=edge;next.length+=1;next})},DrawingLayerNode::Boolean(boolean)=>{if boolean.children.len()>MAX_NODES||!canonical_operation(&boolean.operation){return Err(fault(refused()));}if let Some(id)=boolean.children.get(edge){if id.is_empty()||id.len()>MAX_ID_BYTES{return Err(fault(refused()));}Some(*workspace.addresses.get(identity_text(id,&mut self.scratch)?).ok_or_else(||fault("drawing.clipboard.boolean-references"))?)}else{None}},_=>None};
                if let Some(next)=next{workspace.cycle_stack.last_mut().unwrap().1+=1;let id=identity_text(&layer_base(packet_node(packet,next).ok_or_else(||fault(refused()))?).id,&mut self.scratch)?;if workspace.cycle_active.contains(&id){return Err(fault("drawing.clipboard.boolean-cycle"));}if workspace.cycle_done.contains(&id){return Ok(false);}if workspace.cycle_stack.len()==MAX_NODES{return Err(fault(refused()));}
                    if workspace.cycle_stack.len()==workspace.cycle_stack.capacity(){return Err(fault(refused()));}
                    workspace.cycle_active.insert_key(&id)?;workspace.cycle_stack.push((next,0));
                }else{let id=identity_text(&layer_base(node).id,&mut self.scratch)?;workspace.cycle_active.remove(&id);workspace.cycle_done.insert_key(&id)?;workspace.cycle_stack.pop();}
            },
            33=>{
                cx.set_stage("clipboard-asset-identities");
                let packet=workspace.packet.as_ref().unwrap();let Some((id,asset))=packet.assets.entry_at(self.at)else{self.tree=Some(TreeCursor::new(DrawingLayerAddress{length:1,indices:[0;64]},true));self.source_root=None;self.phase=32;self.at=0;return Ok(false);};
                if id.is_empty()||id.len()>MAX_ID_BYTES||asset.width==0||asset.height==0||asset.bytes().is_empty(){return Err(fault("drawing.clipboard.image-invalid"));}
                let mapped=fresh_identity(DrawingIdentityKind::ImageAsset,&source_doc!(workspace).id,id,self.ordinal,&mut self.material,&mut self.mapped,cx)?;
                if let Some((key,_))=source_doc!(workspace).assets.entry_at(self.asset_search){self.asset_search+=1;if key.len()==mapped.len()&&key==mapped{self.ordinal=self.ordinal.checked_add(1).ok_or_else(||fault(refused()))?;self.asset_search=0;}return Ok(false);}if workspace.asset_identities.values().any(|value|value==mapped){self.ordinal=self.ordinal.checked_add(1).ok_or_else(||fault(refused()))?;self.asset_search=0;return Ok(false);}
                workspace.asset_identities.insert_text(id,&mapped)?;self.ordinal=0;self.asset_search=0;self.at+=1;
            },
            32=>{
                cx.set_stage("clipboard-reference-remap");
                let packet=workspace.packet.as_mut().unwrap();
                if self.source_root.is_none(){let Some(address)=self.tree.as_mut().unwrap().packet(packet)?else{self.tree=None;self.phase=36;self.at=0;return Ok(false);};self.source_root=Some(address);self.reference=0;let node=packet_node_mut(packet,address).ok_or_else(||fault(refused()))?;let id=identity_text(&layer_base(node).id,&mut self.scratch)?;let mapped=workspace.identities.get(id).ok_or_else(||fault(refused()))?;replace_native(&mut layer_base_mut(node).id,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;
                    let attributes=&mut layer_base_mut(node).attributes;for paint in [attributes.fill.as_mut(),attributes.stroke.as_mut().and_then(|stroke|stroke.paint.as_mut())].into_iter().flatten(){if let semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset,..}=paint{let id=identity_text(asset,&mut self.scratch)?;let mapped=workspace.asset_identities.get(id).ok_or_else(||fault("drawing.clipboard.clipboard-image-asset-is-missing"))?;replace_native(asset,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;}}
                    if let Some(source)=attributes.compositing.as_mut().and_then(|compositing|compositing.mask.as_mut()).and_then(|mask|mask.source.as_mut()){let id=identity_text(source,&mut self.scratch)?;if let Some(mapped)=workspace.identities.get(id){replace_native(source,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;}}
                    if let DrawingLayerNode::Text(text)=node{if let Some(path)=&mut text.path{let id=identity_text(&path.layer_id,&mut self.scratch)?;if let Some(mapped)=workspace.identities.get(id){replace_native(&mut path.layer_id,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;}}}
                    match node{DrawingLayerNode::Image(image)=>{let id=identity_text(&image.image_key,&mut self.scratch)?;let mapped=workspace.asset_identities.get(id).ok_or_else(||fault("drawing.clipboard.clipboard-image-asset-is-missing"))?;replace_native(&mut image.image_key,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;},DrawingLayerNode::Trace(trace)=>{let id=identity_text(&trace.source_key,&mut self.scratch)?;let mapped=workspace.asset_identities.get(id).ok_or_else(||fault("drawing.clipboard.clipboard-image-asset-is-missing"))?;replace_native(&mut trace.source_key,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;},DrawingLayerNode::Boolean(boolean)=>{if !canonical_operation(&boolean.operation)||boolean.children.len()>MAX_NODES{return Err(fault("drawing.clipboard.boolean-operation"));}},_=>{}}return Ok(false);}
                if let Some(DrawingLayerNode::Boolean(boolean))=packet_node_mut(packet,self.source_root.unwrap()){if let Some(id)=boolean.children.get_mut(self.reference){if id.is_empty()||id.len()>MAX_ID_BYTES{return Err(fault(refused()));}let original=identity_text(id,&mut self.scratch)?;let mapped=workspace.identities.get(original).ok_or_else(||fault("drawing.clipboard.boolean-references"))?;replace_native(id,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;self.reference+=1;return Ok(false);}}
                self.source_root=None;
            },
            36=>{
                cx.set_stage("clipboard-selection-remap");
                let packet=workspace.packet.as_ref().unwrap();if let Some(id)=packet.selected.get(self.at){if !workspace.visited.insert_key(id)?{return Err(fault("drawing.clipboard.clipboard-selection-must-be-unique"));}let mapped=workspace.identities.get(id).ok_or_else(||fault("drawing.clipboard.clipboard-selection-is-incomplete"))?;workspace.selected.push(copy_identity(mapped,&mut workspace.buffer_admitted,cx)?);self.at+=1;}else{self.phase=34;}
            },
            34=>{
                cx.set_stage("clipboard-placement");
                let mut bounds=None;let mut centroid=[0.0;2];
                if self.placement.position.is_some()&&!matches!(self.placement.anchor,PasteAnchor::Original){let source=ClipboardScene{packet:workspace.packet.as_ref().unwrap(),selected:&workspace.selected};
                    if workspace.placement.is_none(){let bytes=size_of::<semio_s_artifact_draw_drawing_scene_paint::placement::DrawingScenePlacementJob>();let grant=cx.retained_grant();if cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_capacity_bytes<bytes||grant.maximum_depth==0{return Ok(false);}let prepared=semio_s_artifact_draw_drawing_scene_paint::placement::DrawingScenePlacementJob::new(&source,semio_s_artifact_draw_drawing_scene_mounted::limits(),semio_s_artifact_draw_drawing_scene_mounted::algorithms(),0.05).map_err(fault)?;let mut work=semio_framework_value::work::RetainedWorkLedger::new(cx.retained_grant());let Some(root)=work.enter()else{return Ok(false);};if !work.can_step(){work.exit();return Ok(false);}workspace.placement=Some(Box::new(prepared));work.note_source(root);work.exit();cx.consume_retained(work.receipt()).map_err(fault)?;cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()}).map_err(fault)?;cx.consume_fuel(1);return Ok(false);}
                    let job=workspace.placement.as_mut().ok_or_else(||fault(refused()))?;let progress=job.advance_original(&source,cx).map_err(|error|fault(semio_framework_job::OriginalDomainFailure::domain_message(&error)))?;if !progress.done||job.last_turn_work()>0{return Ok(false);}let output=job.result().map_err(fault)?;bounds=output.bounds;centroid=output.centroid;
                }

                let [left,top,right,bottom]=bounds.unwrap_or([0.0;4]);let anchor=match self.placement.anchor{PasteAnchor::Original=>[0.0,0.0],PasteAnchor::Middle=>[(left+right)/2.0,(top+bottom)/2.0],PasteAnchor::Centroid=>centroid,PasteAnchor::BottomLeft=>[left,bottom],PasteAnchor::BottomRight=>[right,bottom],PasteAnchor::TopLeft=>[left,top],PasteAnchor::TopRight=>[right,top]};
                self.offset=self.placement.position.map(|position|[position[0]-anchor[0],position[1]-anchor[1]]).unwrap_or([16.0,16.0]);if !self.offset.iter().all(|value|value.is_finite()){return Err(fault("drawing.clipboard.paste-placement"));}self.phase=35;self.at=0;
            },
            35=>{
                cx.set_stage("clipboard-mutation-plan");
                let packet=workspace.packet.as_mut().unwrap();
                if let Some((id,_))=packet.assets.entry_at(self.at){let mapped=workspace.asset_identities.get(id).ok_or_else(||fault(refused()))?;replace_native(&mut workspace.target,mapped,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;let asset=std::mem::replace(packet.assets.entry_at_mut(self.at).ok_or_else(||fault(refused()))?.1,DrawingImageAsset{width:0,height:0,media_type:Default::default(),source:semio_s_artifact_draw_drawing_model::DrawingImageSource::Inline{hash:Default::default(),data:Vec::new()}});workspace.mutations.push(DrawingMutation::ImportImageAsset(semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset{asset_id:std::mem::take(&mut workspace.target),asset}));self.at+=1;return Ok(false);}
                if let Some(node)=packet.roots.last(){let local=semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&layer_base(node).transform);let translated=semio_s_artifact_draw_drawing_geometry::multiply([1.0,0.0,0.0,1.0,self.offset[0],self.offset[1]],local);let mut matrix=semio_s_artifact_draw_drawing_geometry::multiply(self.inverse,translated);if matches!(node,DrawingLayerNode::Boolean(_)){matrix=semio_s_artifact_draw_drawing_geometry::multiply(matrix,self.destination);}if !matrix.iter().all(|value|value.is_finite()){return Err(fault(refused()));}workspace.buffer_admitted=workspace.buffer_admitted.checked_add(size_of::<DrawingLayerNode>()).filter(|bytes|*bytes<=MAX_NATIVE_BYTES).ok_or_else(||fault(refused()))?;let parent_id=if let Some(parent)=workspace.parent.as_ref(){replace_native(&mut workspace.target,parent,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;Some(std::mem::take(&mut workspace.target))}else{None};let mut node=packet.roots.pop().unwrap();layer_base_mut(&mut node).transform=semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(matrix);workspace.mutations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(parent_id,Some(self.insertion),node));return Ok(false);}self.phase=8;
            },
            41=>{
                cx.set_stage("clipboard-svg-chunks");
                let bulk=self.bulk.as_mut().ok_or_else(||fault(refused()))?;
                if let Some(id)=bulk.selected.pop_front(){workspace.selected.push(copy_identity(&id,&mut workspace.buffer_admitted,cx)?);return Ok(false);}
                if let Some((id,asset))=bulk.assets.pop_front(){workspace.mutations.push(DrawingMutation::ImportImageAsset(semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset{asset_id:id.as_str().into(),asset}));return Ok(false);}
                let Some((parent,at,mut node))=bulk.layers.pop_front()else{self.bulk=None;self.phase=8;return Ok(false);};
                workspace.buffer_admitted=workspace.buffer_admitted.checked_add(size_of::<DrawingLayerNode>()).filter(|bytes|*bytes<=MAX_NATIVE_BYTES).ok_or_else(||fault(refused()))?;
                let (parent_id,at)=match parent{
                    Some(parent)=>(Some(parent.as_str().into()),at),
                    None=>{
                        let [width,height]=bulk.size;let anchor=match self.placement.anchor{PasteAnchor::Original=>[0.0,0.0],PasteAnchor::Middle|PasteAnchor::Centroid=>[width/2.0,height/2.0],PasteAnchor::BottomLeft=>[0.0,height],PasteAnchor::BottomRight=>[width,height],PasteAnchor::TopLeft=>[0.0,0.0],PasteAnchor::TopRight=>[width,0.0]};
                        let offset=self.placement.position.map(|position|[position[0]-anchor[0],position[1]-anchor[1]]).unwrap_or([16.0,16.0]);if !offset.iter().all(|value|value.is_finite()){return Err(fault("drawing.clipboard.paste-placement"));}
                        let local=semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&layer_base(&node).transform);let matrix=semio_s_artifact_draw_drawing_geometry::multiply(self.inverse,semio_s_artifact_draw_drawing_geometry::multiply([1.0,0.0,0.0,1.0,offset[0],offset[1]],local));if !matrix.iter().all(|value|value.is_finite()){return Err(fault(refused()));}
                        layer_base_mut(&mut node).transform=semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(matrix);
                        let parent_id=if let Some(parent)=workspace.parent.as_ref(){replace_native(&mut workspace.target,parent,&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;Some(std::mem::take(&mut workspace.target))}else{None};
                        (parent_id,self.insertion+at)
                    }
                };
                workspace.mutations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(parent_id,Some(at),node));
            },
            20=>{
                cx.set_stage("clipboard-cut-locks");
                if workspace.mutations.capacity()==0{initial_vec(&mut workspace.mutations,workspace.selected.len(),&mut workspace.buffer_admitted,cx)?;}
                if self.at==workspace.selected.len(){self.tree=if source_doc!(workspace).layers.is_empty(){None}else{let mut address=DrawingLayerAddress{length:1,indices:[0;64]};address.indices[0]=0;Some(TreeCursor::new(address,true))};self.source_root=None;self.phase=21;return Ok(false);}
                if self.tree.is_none(){let address=workspace.addresses[&workspace.selected[self.at]];for depth in 1..=address.length{let ancestor=DrawingLayerLocator::node_at(source_doc!(workspace),DrawingLayerAddress{length:depth,..address}).ok_or_else(||fault(refused()))?;if layer_base(ancestor).locked{return Err(fault("drawing.clipboard.unlock-selected-layers-before-cutting"));}}self.tree=Some(TreeCursor::new(address,false));}
                if let Some(address)=self.tree.as_mut().unwrap().step(source_doc!(workspace))?{let node=DrawingLayerLocator::node_at(source_doc!(workspace),address).ok_or_else(||fault(refused()))?;let base=layer_base(node);if base.locked{return Err(fault("drawing.clipboard.unlock-selected-descendants-before-cutting"));}if base.id.is_empty()||base.id.len()>MAX_ID_BYTES{return Err(fault(refused()));}workspace.removed.insert_key(identity_text(&base.id,&mut self.scratch)?)?;}
                else{replace_native(&mut workspace.target,&workspace.selected[self.at],&mut workspace.pending_native,&mut workspace.rejected_native,&mut workspace.retired_native,&mut workspace.buffer_admitted,cx)?;workspace.mutations.push(semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(std::mem::take(&mut workspace.target)));self.at+=1;self.tree=None;}
            },
            21=>{
                cx.set_stage("clipboard-cut-references");
                if self.source_root.is_none(){let Some(tree)=self.tree.as_mut()else{self.phase=8;return Ok(false);};let Some(address)=tree.step(source_doc!(workspace))?else{self.tree=None;self.phase=8;return Ok(false);};self.source_root=Some(address);self.reference=0;return Ok(false);}
                let node=DrawingLayerLocator::node_at(source_doc!(workspace),self.source_root.unwrap()).ok_or_else(||fault(refused()))?;
                let base=layer_base(node);if base.id.len()>MAX_ID_BYTES{return Err(fault(refused()));}
                if base.id.is_empty()||base.id.len()>MAX_ID_BYTES||!workspace.removed.contains(identity_text(&base.id,&mut self.scratch)?){if let DrawingLayerNode::Boolean(boolean)=node{if let Some(id)=boolean.children.get(self.reference){if !id.is_empty()&&id.len()<=MAX_ID_BYTES&&workspace.removed.contains(identity_text(id,&mut self.scratch)?){return Err(fault("drawing.clipboard.cut-used"));}self.reference+=1;return Ok(false);}}}
                self.source_root=None;
            },
            10|11=>{cx.set_stage("clipboard-normalize");let ids=if self.phase==10{&mut workspace.roots}else{&mut workspace.selected};if self.at==ids.len(){if self.phase==10{self.phase=11;self.at=0;}else{let packet=workspace.packet.as_mut().unwrap();initial_vec(&mut packet.roots,workspace.roots.len(),&mut workspace.buffer_admitted,cx)?;initial_vec(&mut packet.selected,workspace.selected.len(),&mut workspace.buffer_admitted,cx)?;self.phase=13;self.at=0;}self.normalize_other=0;return Ok(false);}if self.normalize_other==ids.len(){self.at+=1;self.normalize_other=0;return Ok(false);}let address=workspace.addresses[&ids[self.at]];let other=workspace.addresses[&ids[self.normalize_other]];if self.at!=self.normalize_other&&other.length<address.length&&address.indices[..other.length]==other.indices[..other.length]{workspace.retired_ids.push(ids.remove(self.at));self.normalize_other=0;}else{self.normalize_other+=1;}},
            12=>{cx.set_stage("clipboard-selection");let Some(ArtifactReservedToolInput::Action{interaction,..})=workspace.input.as_ref()else{return Err(fault(refused()));};let ids=&interaction.get().selection[semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN].ids;if self.at==ids.len(){self.phase=1;self.at=0;return Ok(false);}let id=&ids[self.at];if id.is_empty()||id.len()>MAX_ID_BYTES{return Err(fault(refused()));}if !workspace.selected.contains(id){workspace.selected.push(copy_identity(id,&mut workspace.buffer_admitted,cx)?);workspace.roots.push(copy_identity(id,&mut workspace.buffer_admitted,cx)?);}self.at+=1;},
            13=>{cx.set_stage("clipboard-selected-identities");if self.at==workspace.selected.len(){self.phase=2;self.at=0;return Ok(false);}let id=copy_identity(&workspace.selected[self.at],&mut workspace.buffer_admitted,cx)?;workspace.packet.as_mut().unwrap().selected.push(id);self.at+=1;},
            _=>return Err(fault(refused()))
        };Ok(false)
    }
    fn publish(&mut self,request:&ArtifactReservedToolJobRequest<A>,result:Result<(),semio_framework::Fault>)->DrawingJobTurn{
        let workspace=self.owner.as_mut().unwrap();let emit=result.map(|()|{
            let mut emit=Emit::mutations(std::mem::take(&mut workspace.mutations));
            emit.effects=std::mem::take(&mut workspace.effects);emit.interaction_writes=std::mem::take(&mut workspace.interaction_writes);emit
        });
        let completion=&request.completion;
        if let Err(rejected)=completion.complete(emit,EphemeralEmit::default()){
            workspace.rejected_completion=Some(crate::completion::RejectedCompletion::new(rejected));
            return self.outcomes.fault("drawing.clipboard-completion-rejected");
        }
        self.complete=true;DrawingJobTurn::Complete
    }
    fn traversal_close_bytes(&self) -> usize {
        usize::from(self.locator.is_some()) * size_of::<Option<DrawingLayerLocator>>()
            + usize::from(self.footprint.is_some()) * size_of::<Option<DrawingLayerCloneWorkAuthority>>()
            + usize::from(self.tree.is_some()) * size_of::<Option<TreeCursor>>()
    }
    fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.outcomes.terminal_is_empty() {
            return self.outcomes.retirement_demands();
        }
        let copy_bytes = self.traversal_close_bytes();
        if copy_bytes > 0 {
            return Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() });
        }
        if let Some(owner) = &self.layer_clone {
            return owner.close_demands(body);
        }
        if let Some(owner) = &self.asset_clone {
            return owner.close_demands(body);
        }
        if !self.retirement.is_empty() {
            return self.retirement.demands(body);
        }
        if self.encoding.is_some() {
            return self.retirement.next_owner_demands::<NativeEncodeContinuation>(true, &None, body);
        }
        if self.decoding.is_some() {
            return self.retirement.next_owner_demands::<NativeDecodeContinuation>(true, &None, body);
        }
        if let Some(workspace) = self.owner.as_ref().filter(|workspace| workspace.publishing_source()) {
            return workspace.sealing.next_demand();
        }
        self.retirement.next_owner_demands::<Workspace>(self.owner.is_some(), &None, body)
    }
}
impl<A:DrawingApp> DrawingClipboardJob<A>{
    /// ⛽️ A step that charged nothing of its own costs one unit, so no step ever charges past the fuel it was entered with.
    fn turn(&mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->DrawingJobTurn{
        if self.outcomes.faulted(){return DrawingJobTurn::Fault;}
        if self.closing||cx.is_cancelled(){return DrawingJobTurn::Cancelled;}if self.complete{return DrawingJobTurn::Complete;}
        while !cx.should_yield(){if cx.is_cancelled(){return DrawingJobTurn::Cancelled;}let effect_turn=matches!(self.phase,5|34);let fuel_before=cx.fuel_remaining();let result=self.advance(request,cx);if cx.fuel_remaining()==fuel_before{if effect_turn&&matches!(&result,Ok(false)){return DrawingJobTurn::Yield;}cx.consume_fuel(1);}match result{Ok(true)=>return self.publish(request,Ok(())),Ok(false)=>{},Err(error)=>return self.publish(request,Err(error))}}
        DrawingJobTurn::Yield
    }
}
impl<A:DrawingApp> DrawingClipboardJob<A>{
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>)->semio_framework_job::InteractiveJobStep<'a>{
        if !self.closing&&!self.complete&&!cx.is_cancelled(){match self.seal_source(request,cx){Ok(true)=>return semio_framework_job::InteractiveJobStep::Outcome(None),Ok(false)=>{},Err(error)=>return semio_framework_job::InteractiveJobStep::Continuation(error)}}
        let turn=self.turn(request,cx);self.outcomes.lend(turn,cx)
    }
}

impl<A:DrawingApp> Default for DrawingClipboardJob<A>{fn default()->Self{Self::vacant()}}
impl<A:DrawingApp> semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<A> for DrawingClipboardJob<A>{
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<A>,cx:&mut StepContext<'_>,_claim:&mut semio_framework_job::OriginalJobReturnClaim)->semio_framework_job::InteractiveJobStep<'a>{
        if !self.owner.as_ref().is_some_and(|owner|owner.input_captured){
            let bytes=2*size_of::<Option<ArtifactReservedToolInput>>();
            if cx.fuel_remaining()==0||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_copy_bytes<bytes{return semio_framework_job::InteractiveJobStep::Outcome(None);}
            let Some(workspace)=self.owner.as_mut() else{return semio_framework_job::InteractiveJobStep::Continuation(ValueError::invariant("Drawing source is closing").into());};
            workspace.input=request.input.take();workspace.input_captured=true;
            cx.consume_fuel(1);
            return semio_framework_job::InteractiveJobStep::from_callback(cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}).map(|()|None).map_err(Into::into));
        }
        self.step_value(request,cx)
    }
    fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{self.outcomes.borrow_outcome(descriptor)}
    fn begin_close(&mut self){self.closing=true;self.svg=None;self.bulk=None;}
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.demands(body)
    }
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        let step = if self.closing && !self.outcomes.terminal_is_empty() {
            self.outcomes.close_step(cx)?
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.close_demands(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.close_one(body, effect))?
        };
        Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.owner.is_none()&&self.retirement.is_empty()&&self.layer_clone.is_none()&&self.asset_clone.is_none()&&self.encoding.is_none()&&self.decoding.is_none()&&self.locator.is_none()&&self.footprint.is_none()&&self.tree.is_none()&&self.outcomes.terminal_is_empty()}
}
impl<A:DrawingApp> DrawingClipboardJob<A>{
    fn close_one(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let completed = |step| RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), work: 0 });
        if !self.closing {
            return completed(RetainedCloneStep::Progress(Default::default()));
        }
        let copy_bytes = self.traversal_close_bytes();
        if copy_bytes > 0 {
            let before = effect.performed_work();
            let result = effect.performed(1).and_then(|admitted| {
                if !admitted {
                    return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard traversal retirement exceeded original work"));
                }
                self.locator = None;
                self.footprint = None;
                self.tree = None;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
            });
            return RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: result.map_err(Into::into), work: effect.performed_work() - before,
            });
        }
        if let Some(owner) = &mut self.layer_clone {
            let poll = owner.close_step(effect);
            if owner.terminal_is_empty() {
                self.layer_clone = None;
            }
            return poll;
        }
        if let Some(owner) = &mut self.asset_clone {
            let poll = owner.close_step(effect);
            if owner.terminal_is_empty() {
                self.asset_clone = None;
            }
            return poll;
        }
        if !self.retirement.is_empty() {
            return self.retirement.step_granted(body, effect);
        }
        if self.encoding.is_none() && self.decoding.is_none() {
            if let Some(workspace) = self.owner.as_mut().filter(|workspace| workspace.publishing_source()) {
                let turn = workspace.sealing.step(&mut workspace.source, effect);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work });
            }
        }
        let turn = if self.encoding.is_some() {
            self.retirement.begin_granted(&mut self.encoding, effect)
        } else if self.decoding.is_some() {
            self.retirement.begin_granted(&mut self.decoding, effect)
        } else {
            self.retirement.begin_granted(&mut self.owner, effect)
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            work: turn.work,
        })
    }
}
