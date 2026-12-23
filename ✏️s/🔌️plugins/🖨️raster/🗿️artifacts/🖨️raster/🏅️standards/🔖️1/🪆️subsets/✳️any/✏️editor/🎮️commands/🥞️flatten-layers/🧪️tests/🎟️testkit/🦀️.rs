//! 🎟️ Bake fixtures retain one genuine source across private work, handoff and retirement.
use semio_plugin::{Emit,artifact_app_laws::OriginalWorkFixture};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome};
use semio_s_artifact_raster_raster_editor::{RasterCommand,config::RasterConfigMutation,commands::flatten_layers::LayerBakeOwner};
use semio_s_artifact_raster_raster_model::{RasterLayerNode,SemioImageSnapshot,snapshot::RasterSnapshot};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
pub fn loan()->RetainedCloneGrant{semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy().preparation}
pub fn bake<const MERGE:bool>(command:&RasterCommand,document:&RasterSnapshot,cut:Option<usize>)->Result<Option<Emit<RasterMutation,RasterConfigMutation>>,String>{
    drive(LayerBakeOwner::<MERGE>::new(command,document,""),command,document,cut)
}
/// 🚚️ Runs one admitted or refused owner to its emit and closes it.
pub fn drive<const MERGE:bool>(admitted:Result<LayerBakeOwner<MERGE>,semio_framework_value::ValueError>,command:&RasterCommand,document:&RasterSnapshot,cut:Option<usize>)->Result<Option<Emit<RasterMutation,RasterConfigMutation>>,String>{
    let mut caller=OriginalWorkFixture::hosted(semio_plugin::artifact_app_laws::HostLifetimeStock::FUEL);let mut owner=match admitted{Ok(owner)=>owner,Err(error)=>{let message=error.message.to_string();caller.retire_owned(error,loan());caller.finish();return Err(message)}};let mut refused=None;
    for turn in 0..100_000{if owner.output_ready()||cut.is_some_and(|cut|turn>=cut){break}let result=caller.turn(loan(),|cx|{let grant=cx.retained_grant();let (turn,_)=cx.with_original_source_effect(grant,|_,effect|owner.advance(command,document,32768,effect))?.expect("original bake effect funded");semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())});if let Err(error)=result{refused=Some(error);break}assert!(turn<99_999,"bake preparation stalled at {:?}",owner.demands(32768));}
    let mut output=None;if cut.is_none()&&refused.is_none(){assert!(owner.output_ready());let result=caller.turn(loan(),|cx|{let turn=owner.take_emit(cx.retained_grant());let work=turn.work;let result=turn.result.map(|value|if let Some((emit,progress))=value{output=Some(emit);RetainedCloneStep::Progress(progress)}else{RetainedCloneStep::Progress(Default::default())});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(())});if let Err(error)=result{refused=Some(error);}}
    owner.cancel();let close_grant=semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy().close;for turn in 0..100_000{if owner.terminal_is_empty(){break}caller.turn(close_grant,|cx|{let demand=owner.close_demands(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(32768,effect))?;Ok(())}).unwrap();assert!(turn<99_999,"bake close stalled at {:?}",owner.close_demands(32768));}assert!(owner.terminal_is_empty());
    if let Some(error)=refused{if let Some(emit)=output{caller.retire_owned(emit,loan());}let message=error.primary.message().to_owned();caller.retire_owned(error,loan());caller.finish();Err(message)}else{caller.finish();Ok(output)}
}
pub fn composite(document:&RasterSnapshot)->semio_framework_pixels::compositing::layers::RasterStackResult{
    let command=RasterCommand::FlattenLayers(semio_s_artifact_raster_raster_editor::commands::flatten_layers::FlattenLayers{name:Some("Fixture".into())});let emit=bake::<false>(&command,document,None).unwrap().unwrap();
    let layer=emit.artifact_mutations.iter().find_map(|mutation|if let RasterMutation::CreateLayer(create)=mutation{Some(create.layer.as_ref())}else{None}).unwrap();let RasterLayerNode::Pixel{image_key:Some(key),transform,..}=layer else{panic!("bake fixture output layer")};
    let image=emit.artifact_mutations.iter().find_map(|mutation|if let RasterMutation::AddLayerAsset(add)=mutation{Some(add.asset.image())}else{None});let original=if image.is_none(){Some(document.assets.get(&key).unwrap().local_owner::<SemioImageSnapshot>().unwrap())}else{None};let image=image.or_else(||original.as_deref()).unwrap();
    let result=semio_framework_pixels::compositing::layers::RasterStackResult{image:semio_framework_pixels::RasterImage{width:image.width,height:image.height,pixels:image.frames[0].rgba8.clone()},origin:[transform.x-f64::from(image.width)/2.0,transform.y-f64::from(image.height)/2.0],empty:false};
    let mut caller=OriginalWorkFixture::new();caller.retire_owned(emit,loan());caller.finish();result
}
