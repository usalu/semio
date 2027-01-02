//! 🧪️ Real original Drawing issuance lends every authored vector kind without a scene allocation or payload clone.
use semio_framework_io_ports::{VectorSegment, vector::{EmbeddedChildVectorSourceV1, VectorContentRef, VectorGraphSourceV1, VectorShapeRef}};
use semio_framework_value::paged::Utf8Text;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_VECTOR_SOURCE;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:16*1024*1024,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:256}}
fn text(value:&dyn Utf8Text)->String{let mut output=String::new();for at in 0..value.text_chunk_count(){output.push_str(value.text_chunk(at).unwrap())}output}
#[test]
fn original_native_graph_preserves_all_authored_descriptors_and_never_creates_a_scene(){let fixture:serde_json::Value=serde_json::from_str(include_str!("../✅️validation/🧪️.json")).unwrap();let document:DrawingSnapshot=serde_json::from_value(fixture["base"].clone()).unwrap();let source=FixtureSource::from_owner(document);let original=semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c);for denied in [Default::default(),RetainedCloneGrant{maximum_copy_bytes:0,..grant()},RetainedCloneGrant{maximum_depth:0,..grant()}]{let step=DRAWING_VECTOR_SOURCE.read(original,denied).unwrap();assert!(!step.done&&step.graph.is_none());assert_eq!(step.progress,Default::default());}let step=DRAWING_VECTOR_SOURCE.read(original,grant()).unwrap();assert_eq!(step.progress.retained_capacity_bytes,0);assert_eq!(step.progress.released_bytes,0);assert!(step.progress.fits(grant()));let graph=step.graph.unwrap();assert_eq!(graph as*const dyn VectorGraphSourceV1 as*const (),source.borrow().get()as*const DrawingSnapshot as*const ());assert_eq!(text(graph.schema()),"drawing.document");assert_eq!(graph.root_count(),5);assert_eq!(graph.asset_count(),1);let asset=graph.asset(0).unwrap();assert_eq!(text(asset.key),"pixel");assert_eq!((asset.picture.width(),asset.picture.height(),asset.picture.media_type()),(1,1,"image/png"));assert_eq!(semio_framework_value::bytes::encode_base64(&asset.picture.original().to_vec()),fixture["base"]["assets"]["pixel"]["source"]["data"].as_str().unwrap());let mut pending=Vec::new();for at in(0..graph.root_count()).rev(){pending.push(graph.root(at).unwrap());}let mut kinds=Vec::new();while let Some(node)=pending.pop(){let d=node.descriptor();assert_eq!(d.paint.fill_rule(),if text(d.id)=="path"{"evenodd"}else{"nonzero"});match d.content{VectorContentRef::Path(path)=>{kinds.push("path");assert_eq!(path.segment_count(),2);assert!(matches!(path.segment(0),Some(VectorSegment::MoveTo{..})));assert_eq!(d.paint.stop_count(),2);assert_eq!(d.paint.stop(1).unwrap().offset,1.0);assert_eq!(d.paint.dash(1),Some(1.0));},VectorContentRef::Shape(shape)=>{kinds.push("shape");if let Some(VectorShapeRef::Circle{r,..})=shape.primitive(){assert_eq!(r,2.0)}else{panic!("original circle geometry")};},VectorContentRef::Text{content,size,font_family,..}=>{kinds.push("text");assert_eq!(text(content),"Aé🌍");assert_eq!(size,12.0);assert_eq!(font_family,"shareTechMono");},VectorContentRef::Image{key,width,height,..}=>{kinds.push("image");assert_eq!(text(key),"pixel");assert_eq!((width,height),(10.0,10.0));},VectorContentRef::Group{isolation}=>{kinds.push("group");assert!(isolation)},VectorContentRef::Boolean{operation}=>{kinds.push("boolean");assert_eq!(text(operation),"union");assert_eq!(node.reference_count(),2);assert_eq!(text(node.reference(0).unwrap()),"path");},VectorContentRef::Trace{key,threshold,simplify_epsilon}=>{kinds.push("trace");assert_eq!(text(key),"pixel");assert_eq!((threshold,simplify_epsilon),(0.5,1.0));}}for at in(0..node.child_count()).rev(){pending.push(node.child(at).unwrap());}}assert_eq!(kinds,["group","path","text","shape","image","boolean","trace"]);}
#[test]
fn foreign_native_vector_owner_refuses_with_the_paid_original_metadata_receipt(){let source=FixtureSource::from_owner(7usize);let error=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),1),grant()).err().unwrap();assert_eq!(error.retained_progress().copied_bytes,DRAWING_VECTOR_SOURCE.read_demand().copy_bytes);assert_eq!(error.retained_progress().retained_capacity_bytes,0);}

#[test]
fn read_registration_uses_model_dialect_and_canonical_sources(){
 let read=&semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
 let dialect=semio_s_artifact_draw_drawing_model::DRAWING_DIALECT;
 assert_eq!(read.native.identity.artifact_kind,dialect.artifact_kind);
 assert_eq!(read.native.identity.standard,dialect.standard.0);
 assert_eq!(read.native.identity.subset,dialect.subset.0);
 assert!(std::ptr::addr_eq(read.admission,&semio_s_artifact_draw_drawing_model::validation::DRAWING_ADMITTER));
 assert!(std::ptr::addr_eq(read.vector,&DRAWING_VECTOR_SOURCE));
}

#[test]
fn absent_pattern_opacity_remains_absent() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../✅️validation/🧪️.json")).unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️.json")).unwrap();
 let mut document=fixture["base"].clone();
 let mut pattern=law["pattern"].clone();
 pattern.as_object_mut().unwrap().remove("opacity");
 document["layers"][0]["children"][0]["attributes"]["fill"]=pattern;
 let source=FixtureSource::from_owner(serde_json::from_value::<DrawingSnapshot>(document).unwrap());
 let read=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c),grant()).unwrap();
 let graph=read.graph.unwrap();let descriptor=graph.root(0).unwrap().child(0).unwrap().descriptor();
 let Some(semio_framework_io_ports::vector::VectorFillHead::Pattern{opacity,..})=descriptor.paint.fill() else{panic!("pattern descriptor missing")};
 assert_eq!(opacity,None);
}

#[test]
fn pattern_fill_lends_its_key_tile_and_transform() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../✅️validation/🧪️.json")).unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️.json")).unwrap();
 let mut document=fixture["base"].clone();
 document["layers"][0]["children"][0]["attributes"]["fill"]=law["pattern"].clone();
 let document:DrawingSnapshot=serde_json::from_value(document).unwrap();
 let source=FixtureSource::from_owner(document);
 let read=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c),grant()).unwrap();
 assert_eq!(read.progress.retained_capacity_bytes,0);
 let graph=read.graph.unwrap();
 let descriptor=graph.root(0).unwrap().child(0).unwrap().descriptor();
 let Some(semio_framework_io_ports::vector::VectorFillHead::Pattern{asset,width,height,transform,opacity})=descriptor.paint.fill() else{panic!("pattern descriptor missing")};
 let expected=&law["pattern"];
 assert_eq!(opacity,expected["opacity"].as_f64());
 assert_eq!(text(asset),expected["asset"].as_str().unwrap());
 assert_eq!((width,height),(expected["width"].as_f64().unwrap(),expected["height"].as_f64().unwrap()));
 assert_eq!(transform,serde_json::from_value::<[f64;6]>(expected["transform"].clone()).unwrap());
 assert_eq!(text(graph.asset(0).unwrap().key),text(asset));
 let owner=source.borrow();
 let root=owner.get();
 let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=root.layers.get(0).unwrap() else{panic!("group expected")};
 let stored=semio_s_artifact_draw_drawing_model::layer_base(group.children.get(0).unwrap()).attributes.fill.as_ref().unwrap();
 let semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset:authored,..}=stored else{panic!("pattern expected")};
 assert!(std::ptr::addr_eq(asset,authored as &(dyn Utf8Text+Sync)));
}

#[test]
fn conic_fill_lends_its_geometry_and_indexed_stops() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../✅️validation/🧪️.json")).unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️.json")).unwrap();
 let mut document=fixture["base"].clone();
 document["layers"][0]["children"][0]["attributes"]["fill"]=law["conic"].clone();
 let source=FixtureSource::from_owner(serde_json::from_value::<DrawingSnapshot>(document).unwrap());
 let read=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c),grant()).unwrap();
 assert_eq!(read.progress.retained_capacity_bytes,0);
 let graph=read.graph.unwrap();let descriptor=graph.root(0).unwrap().child(0).unwrap().descriptor();
 let Some(semio_framework_io_ports::vector::VectorFillHead::Conic{cx,cy,angle})=descriptor.paint.fill() else{panic!("conic descriptor missing")};
 let expected=&law["conic"];assert_eq!((cx,cy,angle),(expected["cx"].as_f64().unwrap(),expected["cy"].as_f64().unwrap(),expected["angle"].as_f64().unwrap()));
 let stops=expected["stops"].as_array().unwrap();assert_eq!(descriptor.paint.stop_count(),stops.len());
 for(index,expected)in stops.iter().enumerate(){let actual=descriptor.paint.stop(index).unwrap();assert_eq!(actual.offset,expected["offset"].as_f64().unwrap());assert_eq!(actual.color,serde_json::from_value::<[f64;4]>(expected["color"].clone()).unwrap());}
 assert!(descriptor.paint.stop(stops.len()).is_none());
}

#[test]
fn stroke_paint_lends_all_variants_and_independent_indexed_stops() {
 use semio_framework_io_ports::vector::VectorFillHead;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../✅️validation/🧪️.json")).unwrap();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧪️.json")).unwrap();
 for row in law["strokeCases"].as_array().unwrap() {
  let mut document=fixture["base"].clone();
  document["layers"][0]["children"][0]["attributes"]["stroke"]["paint"]=row["paint"].clone();
  let source=FixtureSource::from_owner(serde_json::from_value::<DrawingSnapshot>(document).unwrap());
  let read=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c),grant()).unwrap();
  assert_eq!(read.progress.retained_capacity_bytes,0);assert_eq!(read.progress.released_bytes,0);
  let graph=read.graph.unwrap();let descriptor=graph.root(0).unwrap().child(0).unwrap().descriptor();
  let expected=&row["head"];let n=|key:&str|expected[key].as_f64().unwrap();
  match descriptor.paint.stroke().unwrap().paint.unwrap(){
   VectorFillHead::Solid{color}=>{assert_eq!(row["id"],"solid");assert_eq!(color,serde_json::from_value::<[f64;4]>(expected["color"].clone()).unwrap());},
   VectorFillHead::Linear{x1,y1,x2,y2}=>{assert_eq!(row["id"],"linear");assert_eq!((x1,y1,x2,y2),(n("x1"),n("y1"),n("x2"),n("y2")));},
   VectorFillHead::Radial{cx,cy,r}=>{assert_eq!(row["id"],"radial");assert_eq!((cx,cy,r),(n("cx"),n("cy"),n("r")));},
   VectorFillHead::Conic{cx,cy,angle}=>{assert_eq!(row["id"],"conic");assert_eq!((cx,cy,angle),(n("cx"),n("cy"),n("angle")));},
   VectorFillHead::Pattern{asset,width,height,transform,opacity}=>{assert_eq!(row["id"],"pattern");assert_eq!(opacity,expected["opacity"].as_f64());assert_eq!(text(asset),expected["asset"].as_str().unwrap());assert_eq!((width,height),(n("width"),n("height")));assert_eq!(transform,serde_json::from_value::<[f64;6]>(expected["transform"].clone()).unwrap());let owner=source.borrow();let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=owner.get().layers.get(0).unwrap() else{panic!("group expected")};let stroke=semio_s_artifact_draw_drawing_model::layer_base(group.children.get(0).unwrap()).attributes.stroke.as_ref().unwrap();let Some(semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset:authored,..})=&stroke.paint else{panic!("pattern expected")};assert!(std::ptr::addr_eq(asset,authored as &(dyn Utf8Text+Sync)));},
  }
  let stops=row["stops"].as_array().unwrap();assert_eq!(descriptor.paint.stroke_stop_count(),stops.len());for(index,expected)in stops.iter().enumerate(){let actual=descriptor.paint.stroke_stop(index).unwrap();assert_eq!(actual.offset,expected["offset"].as_f64().unwrap());assert_eq!(actual.color,serde_json::from_value::<[f64;4]>(expected["color"].clone()).unwrap());}assert!(descriptor.paint.stroke_stop(stops.len()).is_none());assert_eq!(descriptor.paint.stop_count(),2);
 }
 for field in ["stroke","paint"] {let mut document=fixture["base"].clone();let attributes=document["layers"][0]["children"][0]["attributes"].as_object_mut().unwrap();if field=="stroke"{attributes.remove("stroke");}else{attributes.get_mut("stroke").unwrap().as_object_mut().unwrap().remove("paint");}let source=FixtureSource::from_owner(serde_json::from_value::<DrawingSnapshot>(document).unwrap());let read=DRAWING_VECTOR_SOURCE.read(semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x4348494c),grant()).unwrap();let graph=read.graph.unwrap();let descriptor=graph.root(0).unwrap().child(0).unwrap().descriptor();assert!(descriptor.paint.stroke().and_then(|v|v.paint).is_none());assert_eq!(descriptor.paint.stroke_stop_count(),0);assert!(descriptor.paint.stroke_stop(0).is_none());assert_eq!(descriptor.paint.stop_count(),2);}
}

#[test]
fn picture_media_does_not_relabel_unknown_as_jpeg(){let f:serde_json::Value=serde_json::from_str(include_str!("picture-media.json")).unwrap();for row in f["cases"].as_array().unwrap(){assert_eq!(picture_media_type(row["input"].as_str().unwrap()),row["expected"].as_str().unwrap());}}
