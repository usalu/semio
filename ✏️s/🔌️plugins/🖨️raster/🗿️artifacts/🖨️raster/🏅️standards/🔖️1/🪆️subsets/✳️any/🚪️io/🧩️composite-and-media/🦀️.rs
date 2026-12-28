//! 🧩️ Composite rendering, the gif87a bridge and the media export and import ports.

use super::*;

use semio_framework_pixels_layer_style_render::StyledStackJob;

#[path="🧵️prepare/🦀️.rs"]
mod retained_prepare;
pub use retained_prepare::RasterStackPreparation as RasterStackPreparationWork;
#[path="🧵️work/🦀️.rs"]
mod retained_composite;
pub use retained_composite::RasterCompositeWork;

//#region 🔖️Composite

/// 🎚️ The compositor content of one adjustment layer; the error names the offending field.
fn adjustment_content(kind:&str,params:&semio_s_artifact_raster_raster_model::RasterOwnedMap<semio_framework_value::DslValue>)->Result<RasterStackContent,&'static str> {
    if kind!="brightnessContrast" {return semio_s_artifact_raster_raster_model::effect_from_params(kind,params).map(RasterStackContent::Effect);}
    let (brightness,contrast)=semio_s_artifact_raster_raster_model::brightness_contrast_from_lookup(&|name|params.get(name))?;
    Ok(RasterStackContent::BrightnessContrast {brightness,contrast})
}

fn stack_transform(value:&RasterTransform)->RasterStackTransform {
    RasterStackTransform {x:value.x,y:value.y,a:value.a,b:value.b,c:value.c,d:value.d}
}

/// 💄️ The layer styles of a tree, keyed by layer id as the compositor stack is.
pub fn layer_styles(layers:&[RasterLayerNode])->BTreeMap<String,semio_s_artifact_raster_raster_model::LayerStyle> {
    let mut styles=BTreeMap::new();let mut pending:Vec<&RasterLayerNode>=layers.iter().collect();
    while let Some(layer)=pending.pop() {
        if let Some(style)=semio_s_artifact_raster_raster_model::layer_style(layer) {styles.insert(layer_node_id(layer).to_owned(),style.clone());}
        if let RasterLayerNode::Group {children,..}=layer {pending.extend(children);}
    }
    styles
}

/// 🌉️ Resolves materialized asset children once; geometry and mask coverage belong to the shared stack job.
struct RasterStackAssets<'a> {
    pub assets:&'a semio_s_artifact_raster_raster_model::RasterOwnedMap<semio_s_artifact_raster_raster_model::RasterAssetChild>,
    pub images:BTreeMap<String,Arc<RasterImage>>,
    nodes:usize,
}
impl RasterStackAssets<'_> {
    fn image(&mut self,key:&str)->Result<(),String>{
        if self.images.contains_key(key){return Ok(());}
        let handle=self.assets.get(key).ok_or_else(||format!("layer references missing asset {key:?}"))?;
        let image=handle.local_owner::<SemioImageSnapshot>().ok_or_else(||format!("asset {key:?} must be materialized before rendering"))?;
        let count=validate_extent(image.width,image.height).map_err(|error|error.to_string())?;
        let frame=image.frames.first().ok_or("a layer's image asset carries no decoded frame")?;
        if frame.rgba8.len()!=count*4{return Err("a layer's image asset frame length does not match width*height*4".into());}
        self.images.insert(key.to_owned(),Arc::new(RasterImage {width:image.width,height:image.height,pixels:Vec::with_capacity(count*4)}));Ok(())
    }
    fn mask(&mut self,value:&Option<semio_s_artifact_raster_raster_model::RasterLayerMask>)->Result<Option<RasterStackMask>,String>{
        let Some(mask)=value else{return Ok(None);};
        if mask.enabled{if let Some(key)=&mask.image_key{self.image(key)?;}}
        Ok(Some(RasterStackMask {enabled:mask.enabled,linked:mask.linked,invert:mask.invert,width:mask.width,height:mask.height,image_key:mask.image_key.clone(),transform:stack_transform(&mask.transform)}))
    }
    fn layers(&mut self,layers:&[RasterLayerNode],depth:usize)->Result<Vec<RasterStackLayer>,String>{
        use semio_s_artifact_raster_raster_model::{layer_opacity, layer_blend_mode, layer_transform};
        if depth>32{return Err("layer nesting exceeds compositor budget".into());}
        let mut output=Vec::with_capacity(layers.len());
        for layer in layers{
            self.nodes+=1;if self.nodes>1024{return Err("layer count exceeds compositor budget".into());}
            let (content,mask)=match layer{
                RasterLayerNode::Pixel {image_key,width,height,mask,..}=>{
                    if let Some(key)=image_key{self.image(key)?;}
                    (RasterStackContent::Pixel {width:*width,height:*height,image_key:image_key.clone()},self.mask(mask)?)
                }
                RasterLayerNode::Group {children,mask,..}=>(RasterStackContent::Group(self.layers(children,depth+1)?),self.mask(mask)?),
                RasterLayerNode::Adjustment {adjustment_kind,params,..}=>(adjustment_content(adjustment_kind,params).map_err(|field|format!("adjustment layer {adjustment_kind:?} cannot be composited: invalid {field:?}"))?,None),
            };
            output.push(RasterStackLayer {clipping:semio_s_artifact_raster_raster_model::layer_clipping(layer),id:layer_node_id(layer).to_owned(),visible:layer_visible(layer),opacity:f64::from(layer_opacity(layer)),blend_mode:layer_blend_mode(layer).composite(),transform:stack_transform(layer_transform(layer)),mask,content});
        }
        Ok(output)
    }
}

/// 🏁️ How far the first unturned, unscaled picture of `layers` starts from the pixel grid of its group, `offset` being where
/// their parent groups moved them.
fn grid_phase(layers:&[RasterLayerNode],offset:[f64;2])->Option<[f64;2]> {
    layers.iter().find_map(|layer| {
        let transform=semio_s_artifact_raster_raster_model::layer_transform(layer);
        if [transform.a,transform.b,transform.c,transform.d]!=[1.0,0.0,0.0,1.0] {return None;}
        let at=[offset[0]+transform.x,offset[1]+transform.y];
        match layer {
            RasterLayerNode::Pixel {width:Some(width),height:Some(height),..} => {
                let corner=[at[0]-f64::from(*width)/2.0,at[1]-f64::from(*height)/2.0];
                let first=semio_framework_pixels::compositing::layers::on_pixel_grid(corner);
                Some([corner[0]-first[0],corner[1]-first[1]])
            }
            RasterLayerNode::Group {children,..} => grid_phase(children,at),
            _ => None,
        }
    })
}

/// 🧭️ The placement under which the `merged` layers inside the groups at `path` are baked: the product of those groups'
/// transforms, so the bake samples the very points the picture shows. Where that product shrinks, baking there would drop
/// pixels the group keeps at full size, so the bake keeps the layers' own size and only puts them on their own pixel grid;
/// [`raster_placed_under`] carries that shift into the merged layer's placement. Layers on one grid then merge exactly;
/// a layer half a pixel off that grid lands at most half a layer pixel, less than half a document pixel, from where it was.
pub fn raster_bake_parent(document:&RasterSnapshot,path:&[usize],merged:&[RasterLayerNode])->[f64;6] {
    const IDENTITY:[f64;6]=[1.0,0.0,0.0,1.0,0.0,0.0];
    let mut layers=document.layers.as_slice();let mut world=IDENTITY;
    for &index in path {
        let Some(node @ RasterLayerNode::Group {children,..})=layers.get(index) else {return IDENTITY;};
        world=multiply(world,semio_s_artifact_raster_raster_model::layer_transform(node).as_affine());layers=children;
    }
    let [a,b,c,d,..]=world;let (square,determinant)=(a*a+b*b+c*c+d*d,a*d-b*c);
    let smallest=(square-(square*square-4.0*determinant*determinant).max(0.0).sqrt())/2.0;
    if smallest>=1.0-1e-9 {return world;}
    let [across,down]=grid_phase(merged,[0.0;2]).unwrap_or([0.0;2]);
    [1.0,0.0,0.0,1.0,-across,-down]
}

/// 🧩️ The transform inside `parent` of a picture baked under it whose centre lies at `centre` of the document: `parent`
/// undone, so the groups show the baked pixels exactly where they were.
pub fn raster_placed_under(parent:[f64;6],centre:[f64;2])->RasterTransform {
    let [a,b,c,d,x,y]=parent;let determinant=a*d-b*c;let (across,down)=(centre[0]-x,centre[1]-y);
    RasterTransform {x:(d*across-c*down)/determinant,y:(a*down-b*across)/determinant,a:d/determinant,b:-b/determinant,c:-c/determinant,d:a/determinant}
}

/// 📐️ The top left corner of the composite view: the least corner of every visible pixel layer, computed as the stack job does.
pub fn raster_view_origin(document:&RasterSnapshot)->Option<[f64;2]> {raster_view_bounds(document).map(|[left,top,_,_]|[left,top])}

/// 📏️ `[left, top, right, bottom]` of every visible pixel layer in document space.
pub fn raster_view_bounds(document:&RasterSnapshot)->Option<[f64;4]> {
    fn visit(document:&RasterSnapshot,layers:&[RasterLayerNode],parent:[f64;6],depth:usize,bounds:&mut [f64;4]){
        for layer in layers.iter().filter(|layer|layer_visible(layer)){
            let transform=semio_s_artifact_raster_raster_model::layer_transform(layer).as_affine();
            match layer{
                RasterLayerNode::Group {children,..} if depth<32=>visit(document,children,multiply(parent,transform),depth+1,bounds),
                RasterLayerNode::Pixel {image_key,width,height,..}=>{
                    let image=image_key.as_ref().and_then(|key|document.assets.get(key)).and_then(|asset|asset.local_owner::<SemioImageSnapshot>());
                    let (source_width,source_height)=image.as_ref().map_or((1,1),|image|(image.width,image.height));
                    let extent=|stated:Option<u32>,own:u32|f64::from(stated.unwrap_or(if image.is_some(){own}else{512}));
                    let (across,down)=(extent(*width,source_width),extent(*height,source_height));
                    let world=multiply(parent,multiply(transform,[across/f64::from(source_width),0.0,0.0,down/f64::from(source_height),-across/2.0,-down/2.0]));
                    for (x,y) in [(0.0,0.0),(f64::from(source_width),0.0),(0.0,f64::from(source_height)),(f64::from(source_width),f64::from(source_height))]{
                        let (x,y)=(world[0]*x+world[2]*y+world[4],world[1]*x+world[3]*y+world[5]);
                        bounds[0]=bounds[0].min(x);bounds[1]=bounds[1].min(y);bounds[2]=bounds[2].max(x);bounds[3]=bounds[3].max(y);
                    }
                }
                _=>{}
            }
        }
    }
    let mut bounds=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];
    visit(document,&document.layers,[1.0,0.0,0.0,1.0,0.0,0.0],0,&mut bounds);
    bounds.iter().all(|value|value.is_finite()).then_some(bounds)
}

/// 🧵️ Copies each unique source image in bounded grants from one captured immutable document.
pub struct RasterStackPreparation {
    pub layers:Vec<RasterStackLayer>,
    pub images:BTreeMap<String,Arc<RasterImage>>,
    keys:Vec<String>,
    styles:BTreeMap<String,semio_s_artifact_raster_raster_model::LayerStyle>,
    pub index:usize,
    cancelled:bool,
}
impl RasterStackPreparation {
    pub fn new(document:&RasterSnapshot)->Result<Self,String> {Self::from_layers(document,&document.layers)}
    pub fn from_layers(document:&RasterSnapshot,source:&[RasterLayerNode])->Result<Self,String> {
        let mut assets=RasterStackAssets {assets:&document.assets,images:BTreeMap::new(),nodes:0};
        let layers=assets.layers(source,0)?;
        let keys=assets.images.keys().cloned().collect();
        Ok(Self {layers,images:assets.images,keys,styles:layer_styles(source),index:0,cancelled:false})
    }
    pub fn advance(&mut self,document:&RasterSnapshot,maximum:usize)->Result<bool,String> {
        if self.cancelled {return Err("Composite preparation cancelled".into());}
        let mut remaining=maximum.min(32768);
        while remaining>0&&self.index<self.keys.len() {
            let key=&self.keys[self.index];
            let source=document.assets.get(key).and_then(|asset|asset.local_owner::<SemioImageSnapshot>()).ok_or("Composite source image is unavailable")?;
            let image=Arc::get_mut(self.images.get_mut(key).unwrap()).ok_or("Composite preparation was shared before completion")?;
            let frame=source.frames.first().ok_or("Composite source image has no frame")?;
            let total=image.width as usize*image.height as usize;
            if source.width!=image.width||source.height!=image.height||frame.rgba8.len()!=total*4 {return Err("Composite source extent changed".into());}
            let start=image.pixels.len()/4;let end=total.min(start+remaining);
            image.pixels.extend_from_slice(&frame.rgba8[start*4..end*4]);remaining-=end-start;
            if end==total {self.index+=1;}
        }
        Ok(self.index==self.keys.len())
    }
    /// 💄️ Paints the layer styles in bounded turns, asking `checkpoint` between them; `anchor` is the pixel grid of the composite.
    pub fn into_job(self,anchor:Option<[f64;2]>,checkpoint:&mut dyn FnMut()->Result<(),String>)->Result<RasterStackJob,String> {
        if self.cancelled||self.index!=self.keys.len() {return Err("Composite preparation is incomplete or cancelled".into());}
        let input=RasterStackInput {layers:self.layers,images:self.images.into_iter().map(|(key,image)|(key,semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(image)))).collect()};
        let mut styling=StyledStackJob::new(input,self.styles,anchor);
        while !styling.done() {checkpoint()?;styling.advance(65536).map_err(|error|error.to_string())?;}
        Ok(RasterStackJob::new(styling.take_input().map_err(|error|error.to_string())?))
    }
    pub fn cancel(&mut self) {self.cancelled=true;self.layers.clear();self.images.clear();self.keys.clear();self.styles.clear();}
}

const STACK_STOCK:semio_framework_value::RetainedCloneGrant=semio_framework_value::RetainedCloneGrant {maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};

/// ⏱️ Advances bounded stack work and yields before another physical allocation.
fn advance_stack_turn(job:&mut RasterStackJob,budget:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)
    -> semio_framework_value::RetainedWorkOutcome<(semio_framework_pixels::editing::PixelProgress,semio_framework_value::RetainedCloneProgress)>
{
    use semio_framework_pixels::editing::PixelEditError;
    use semio_framework_value::{RetainedWorkOutcome,ValueError,ValueRefusalKind,work::RetainedWorkLedger};
    let remaining = match effect.remaining_work_units() {
        Ok(remaining) => remaining,
        Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 },
    };
    let budget = budget.min(usize::try_from(remaining).unwrap_or(usize::MAX));
    let mut ledger = RetainedWorkLedger::new(effect.grant());
    let mut work = 0;
    let mut state = job.progress();
    let mut failure = None;
    while (work as usize) < budget {
        if state.done || ledger.blocked() || effect.actual().is_some() { break; }
        let turn = job.advance((budget - work as usize).min(1 << 20),&mut ledger,effect.actual());
        let performed = job.last_turn_work();
        work += performed;
        match turn {
            Ok(next) => state = next,
            Err(error) => {
                failure = Some(match error {
                    PixelEditError::Invalid(message) => message,
                    PixelEditError::Incomplete => "Pixel operation is incomplete",
                    PixelEditError::Cancelled => "Pixel operation cancelled",
                });
                break;
            }
        }
        if performed == 0 { break; }
    }
    let progress = ledger.receipt();
    let paid = if work == 0 { Ok(true) } else { effect.performed(work) };
    let result = match paid {
        Err(error) => Err(error.with_retained_progress(progress)),
        Ok(false) if work != 0 => Err(ValueError::literal(ValueRefusalKind::WorkLimit,"composite exceeded original work").with_retained_progress(progress)),
        _ => match failure {
            Some(message) => Err(ValueError::literal(ValueRefusalKind::InvalidValue,message).with_retained_progress(progress)),
            None => Ok((state,progress)),
        },
    };
    RetainedWorkOutcome { result, work:u128::from(work) }
}

/// ⏱️ Drives one caller-bounded turn at the blocking export edge.
pub fn advance_stack(job:&mut RasterStackJob,budget:usize)->Result<semio_framework_pixels::editing::PixelProgress,String> {
    use semio_framework_pixels::{BlockingTurns,EffectTurns};
    let mut turns = BlockingTurns::new(u64::try_from(budget).unwrap_or(u64::MAX));
    let turn = turns.turn(STACK_STOCK,|effect| advance_stack_turn(job,budget,effect)).map_err(|error|error.to_string())?;
    let (progress,_) = turn.result.map_err(|error|error.to_string())?;
    if !progress.done && turn.work==0 { return Err("Composite made no progress under its ledger".into()); }
    Ok(progress)
}

/// 🧱️ Prepares exports with the same mask and layer compositor used by interactive surfaces.
pub fn raster_composite_job(document:&RasterSnapshot)->Result<RasterStackJob,String>{raster_composite_job_with(document,&mut ||Ok(()))}

/// ⏱️ [`raster_composite_job`] that asks `checkpoint` between bounded turns, so a caller can cancel.
pub fn raster_composite_job_with(document:&RasterSnapshot,checkpoint:&mut dyn FnMut()->Result<(),String>)->Result<RasterStackJob,String>{
    let mut preparation=RasterStackPreparation::new(document)?;
    while !preparation.advance(document,32768)? {checkpoint()?;}
    let canvas=&document.canvas;
    let mut job=preparation.into_job(Some([canvas.x,canvas.y]),checkpoint)?;
    job.frame([canvas.x,canvas.y],[canvas.width,canvas.height]);
    Ok(job)
}

/// 🖼️ Flattens the canvas rectangle of the visible layers through the shared compositor into the image export hub.
pub fn raster_composite_image(document:&RasterSnapshot)->Result<SemioImageSnapshot,String> {raster_composite_image_with(document,&mut ||Ok(()))}

/// ⏱️ [`raster_composite_image`] that asks `checkpoint` between bounded turns, so a caller can cancel.
pub fn raster_composite_image_with(document:&RasterSnapshot,checkpoint:&mut dyn FnMut()->Result<(),String>)->Result<SemioImageSnapshot,String> {
    let mut job=raster_composite_job_with(document,checkpoint)?;
    loop {checkpoint()?;if advance_stack(&mut job,65536)?.done {break;}}
    let output=job.into_result(&mut semio_framework_pixels::BlockingTurns::new(65536)).map_err(|e|e.to_string())?;
    if output.empty{return Err("no visible pixel layer: there is nothing to flatten into a raster composite".into());}
    let image=output.image;
    Ok(SemioImageSnapshot {schema:STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(),width:image.width,height:image.height,colorspace:SemioColorspace::Rgba,bit_depth:8,frames:vec![SemioImageFrame {delay_ms:0,rgba8:image.pixels}],icc:None,metadata:Vec::new()})
}

/// 📥️ Creates one editable pixel layer backed by the decoded source image.
pub fn raster_document_from_semio_image(image: SemioImageSnapshot, id_prefix: &str, title: &str) -> Result<RasterSnapshot, String> {
    let pixels = validate_extent(image.width, image.height).map_err(|error| format!("{id_prefix}: {error}"))?;
    if image.frames.is_empty() || image.frames.iter().any(|frame| frame.rgba8.len() != pixels * 4) {
        return Err(format!("{id_prefix}: decoded image frames must match the RGBA8 extent"));
    }
    let asset_key = semio_s_artifact_raster_raster_model::create_raster_id(&format!("{id_prefix}-asset"));
    let mut layer = semio_s_artifact_raster_raster_model::create_pixel_layer(title, image.width, image.height);
    if let RasterLayerNode::Pixel { image_key, .. } = &mut layer {
        *image_key = Some(asset_key.clone());
    }
    let canvas = semio_s_artifact_raster_raster_model::RasterCanvas::centered(image.width, image.height);
    let handle = image_content_child_handle(&asset_key, &image).with_local_owner(Arc::new(image));
    let mut assets = RasterOwnedMap::new();
    assets.insert(asset_key, handle).map_err(|rejected| rejected.reason.to_string())?;
    Ok(RasterSnapshot { schema: RASTER_DOCUMENT_SCHEMA.into(), id: semio_s_artifact_raster_raster_model::create_raster_id(id_prefix), title: Some(title.into()), canvas, guides: Vec::new(), layers: vec![layer], assets })
}
//#endregion 🔖️Composite

//#region 🔖️MediaImport
/// 🎞️ Decodes an incoming `image:in` PNG payload into an `(asset_id, asset, layer)` triple, ready to
/// be emitted as two real semantic mutations (`add-layer-asset` then `create-layer`) instead of a
/// whole-document replace — the dispatch enum has no such variant anymore. `png_base64` is raw
/// (unprefixed) base64 PNG bytes — the same convention `shooting_engine::shooting_photo_media`
/// produces on `photos:out` and the Vector→Raster run-crate converter produces for a draw
/// `vector:out` source. Real decode through `s.stdio.semio/v1/image` (`semio_image_from_png_bytes`)
/// recovers the real width/height instead of leaving them unset, and re-encodes through the real
/// serializer instead of storing the caller's bytes verbatim.
pub fn raster_image_layer_and_asset(png_base64: &str) -> Result<(String, SemioImageSnapshot, RasterLayerNode), String> {
    let bytes = semio_framework_io_base64::base64_standard_decode(png_base64.as_bytes()).map_err(|error| error.to_string())?;
    let mut image = semio_image_from_png_bytes(&bytes)?;
    if let Some(transform) = semio_framework_pixels_colour::transform_for(&bytes).map_err(|refusal| refusal.message().to_string())? {
        for frame in &mut image.frames {
            transform.apply(&mut frame.rgba8);
        }
    }
    image.bit_depth = 8;
    image.icc = None;
    let asset_key = semio_s_artifact_raster_raster_model::create_raster_id("image-in-asset");
    let mut layer = semio_s_artifact_raster_raster_model::create_pixel_layer("Imported Image", image.width, image.height);
    if let RasterLayerNode::Pixel { image_key, .. } = &mut layer {
        *image_key = Some(asset_key.clone());
    }
    Ok((asset_key, image, layer))
}
//#endregion 🔖️MediaImport
