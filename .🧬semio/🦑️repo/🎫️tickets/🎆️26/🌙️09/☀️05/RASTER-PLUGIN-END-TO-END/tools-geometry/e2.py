import sys;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
rec="🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs"
edit(rec,
 ("use crate::{RasterLayerNode, RasterLayerMask, RasterOwnedMap, RasterAssetChild};","use crate::{RasterCanvas, RasterGuide, RasterLayerNode, RasterLayerMask, RasterOwnedMap, RasterAssetChild};"),
 (" title:Option<String>,\n layers:Vec<RasterNativeLayer>,"," title:Option<String>,\n #[dsl(block)]\n canvas:RasterCanvas,\n guides:Vec<RasterGuide>,\n layers:Vec<RasterNativeLayer>,"),
 (" locked:bool,\n opacity:f32,"," locked:bool,\n clipping:bool,\n opacity:f32,"),
 ('return Err(limit(ValueRefusalKind::OwnershipLimit,"Raster asset map capacity"))}\n if s.layers','return Err(limit(ValueRefusalKind::OwnershipLimit,"Raster asset map capacity"))}\n s.canvas.validate().map_err(invalid)?;crate::validate_raster_guides(&s.guides).map_err(invalid)?;plan.add(3+2*s.guides.len(),maximum)?;\n if s.layers'),
 ("layers:control.allocate_vec(plan.layers)?,assets:control.allocate_vec(s.assets.len())?","canvas:s.canvas,guides:control.allocate_vec(s.guides.len())?,layers:control.allocate_vec(plan.layers)?,assets:control.allocate_vec(s.assets.len())?"),
 (" for(key,child)in s.assets.iter(){\n     let dialect"," output.guides.extend_from_slice(&s.guides);\n for(key,child)in s.assets.iter(){\n     let dialect"),
 ("visible:*visible,locked:*locked,opacity:*opacity,blend:","visible:*visible,locked:*locked,clipping:*clipping,opacity:*opacity,blend:"),
 ('let(kind,id,name,visible,locked,opacity,blend,transform,mask)=match node{','let(kind,id,name,visible,locked,clipping,opacity,blend,transform,mask)=match node{'),
 ('RasterLayerNode::Pixel{id,name,visible,locked,opacity,blend_mode,transform,mask,..}=>("pixel",id,name,visible,locked,opacity','RasterLayerNode::Pixel{id,name,visible,locked,clipping,opacity,blend_mode,transform,mask,..}=>("pixel",id,name,visible,locked,clipping,opacity'),
 ('RasterLayerNode::Group{id,name,visible,locked,opacity,blend_mode,transform,mask,..}=>("group",id,name,visible,locked,opacity','RasterLayerNode::Group{id,name,visible,locked,clipping,opacity,blend_mode,transform,mask,..}=>("group",id,name,visible,locked,clipping,opacity'),
 ('RasterLayerNode::Adjustment{id,name,visible,locked,opacity,blend_mode,transform,..}=>("adjustment",id,name,visible,locked,opacity','RasterLayerNode::Adjustment{id,name,visible,locked,clipping,opacity,blend_mode,transform,..}=>("adjustment",id,name,visible,locked,clipping,opacity'),
 ('let mut rows=1usize.checked_add(self.assets.len())','self.canvas.validate().map_err(invalid)?;crate::validate_raster_guides(&self.guides).map_err(invalid)?;\n let mut rows=(4+2*self.guides.len()).checked_add(self.assets.len())'),
 ("title:self.title,layers:control.allocate_vec(root_ids.len())?","title:self.title,canvas:self.canvas,guides:self.guides,layers:control.allocate_vec(root_ids.len())?"))

edit("🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🦀️.rs",
 ("let RasterNativeDocument { schema, id, title, layers,","let RasterNativeDocument { schema, id, title, canvas, guides, layers,"),
 ("RasterSnapshot { schema, id, title, layers: Vec::new()","RasterSnapshot { schema, id, title, canvas, guides, layers: Vec::new()"))

edit("🚪️io/📝️text/📸️snapshot/🦀️.rs",
 ('title: Some("Untitled".into()), layers: Vec::new()','title: Some("Untitled".into()), canvas: Default::default(), guides: Vec::new(), layers: Vec::new()'))
edit("🚪️io/📝️text/📸️snapshot/📖️.grammar.semio",
 ('{"title" "=" TEXT} | {"layers"','{"title" "=" TEXT} | {"canvas" "{" canvas-field* "}"} | {"guides" "=" "[" guide* "]"} | {"layers"'),
 ('{"locked" "=" BOOL} | {"opacity"','{"locked" "=" BOOL} | {"clipping" "=" BOOL} | {"opacity"'),
 ('transform-field = ','canvas-field = {"x" "=" number} | {"y" "=" number} | {"width" "=" INT} | {"height" "=" INT}\nguide = "{" "axis" "=" TEXT "position" "=" number "}"\ntransform-field = '))

sq="🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"
edit(sq,
 ("use crate::{RasterLayerMask, RasterLayerNode, RasterOwnedMap, RasterTransform};","use crate::{RasterCanvas, RasterGuide, RasterGuideAxis, RasterLayerMask, RasterLayerNode, RasterOwnedMap, RasterTransform};"),
 (" p.check_rows(s.assets.len())?;for(i,(key,child))"," let(x,y)=(scalar64(&mut p,s.canvas.x)?,scalar64(&mut p,s.canvas.y)?);p.insert_key(\"raster_canvas\",1,&[Cell::Integer(x),Cell::Integer(y),Cell::Integer(i64::from(s.canvas.width)),Cell::Integer(i64::from(s.canvas.height))])?;\n p.check_rows(s.guides.len())?;for(i,guide)in s.guides.iter().enumerate(){let axis=match guide.axis{RasterGuideAxis::Horizontal=>\"horizontal\",RasterGuideAxis::Vertical=>\"vertical\"};let position=scalar64(&mut p,guide.position)?;p.insert(\"raster_guide\",&[Cell::Integer(1),Cell::Integer(ordinal(i)?),Cell::Text(axis),Cell::Integer(position)])?;}\n p.check_rows(s.assets.len())?;for(i,(key,child))"),
 ('let(kind,id,name,visible,locked,opacity,blend,t,mask)=match node{','let(kind,id,name,visible,locked,clipping,opacity,blend,t,mask)=match node{'),
 ('RasterLayerNode::Pixel{id,name,visible,locked,opacity,blend_mode,transform,mask,..}=>("pixel",id,name,visible,locked,opacity','RasterLayerNode::Pixel{id,name,visible,locked,clipping,opacity,blend_mode,transform,mask,..}=>("pixel",id,name,visible,locked,clipping,opacity'),
 ('RasterLayerNode::Group{id,name,visible,locked,opacity,blend_mode,transform,mask,..}=>("group",id,name,visible,locked,opacity','RasterLayerNode::Group{id,name,visible,locked,clipping,opacity,blend_mode,transform,mask,..}=>("group",id,name,visible,locked,clipping,opacity'),
 ('RasterLayerNode::Adjustment{id,name,visible,locked,opacity,blend_mode,transform,..}=>("adjustment",id,name,visible,locked,opacity','RasterLayerNode::Adjustment{id,name,visible,locked,clipping,opacity,blend_mode,transform,..}=>("adjustment",id,name,visible,locked,clipping,opacity'),
 ("Cell::Integer(i64::from(*locked)),Cell::Integer(opacity),","Cell::Integer(i64::from(*locked)),Cell::Integer(i64::from(*clipping)),Cell::Integer(opacity),"),
 ('const TABLES:[(&str,usize);23]=[("raster_document",4),','const TABLES:[(&str,usize);25]=[("raster_document",4),("raster_canvas",5),("raster_guide",5),'),
 ('("raster_layer",11),','("raster_layer",12),'),
 ("row.integer(9)?)?;Reconstruction","row.integer(10)?)?;Reconstruction"),
 ("let locked=Self::boolean(row,8)?;","let locked=Self::boolean(row,8)?;let clipping=Self::boolean(row,9)?;"),
 ("self.text(row,10)?.parse()","self.text(row,11)?.parse()"),
 ("RasterSnapshot{schema:String::new(),id:String::new(),title:None,layers:vec![root]","RasterSnapshot{schema:String::new(),id:String::new(),title:None,canvas:Default::default(),guides:Vec::new(),layers:vec![root]"),
 ("let mut r=Reader::new(database,control)?;let document=r.take(\"raster_document\",1)?;let mut owner=SnapshotOwned(Some(RasterSnapshot{schema:r.text(document,1)?,id:r.text(document,2)?,title:r.optional_text(document,3)?,layers:Vec::new()",
  "let mut r=Reader::new(database,control)?;let document=r.take(\"raster_document\",1)?;\n let row=r.take(\"raster_canvas\",1)?;let canvas=RasterCanvas{x:r.real(row,1)?,y:r.real(row,2)?,width:Reader::unsigned(row,3)?,height:Reader::unsigned(row,4)?};canvas.validate().map_err(invalid)?;\n let rows=r.list(\"raster_guide\",1,1,2)?;if rows.len()>crate::RASTER_MAXIMUM_GUIDES{return Err(invalid(\"Raster guide capacity\"))}let mut guides=Vec::new();for row in rows{let axis=match row.text(3)?{\"horizontal\"=>RasterGuideAxis::Horizontal,\"vertical\"=>RasterGuideAxis::Vertical,_=>return Err(invalid(\"Raster guide axis\"))};guides.push(RasterGuide{axis,position:r.real(row,4)?});}crate::validate_raster_guides(&guides).map_err(invalid)?;\n let mut owner=SnapshotOwned(Some(RasterSnapshot{schema:r.text(document,1)?,id:r.text(document,2)?,title:r.optional_text(document,3)?,canvas,guides,layers:Vec::new()"))
edit("🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql",
 ("CREATE TABLE raster_scalar64","CREATE TABLE raster_canvas(id INTEGER PRIMARY KEY REFERENCES raster_document(id), x INTEGER NOT NULL REFERENCES raster_scalar64(id), y INTEGER NOT NULL REFERENCES raster_scalar64(id), width INTEGER NOT NULL, height INTEGER NOT NULL);\nCREATE TABLE raster_guide(id INTEGER PRIMARY KEY, document INTEGER NOT NULL REFERENCES raster_document(id), ordinal INTEGER NOT NULL, axis TEXT NOT NULL, position INTEGER NOT NULL REFERENCES raster_scalar64(id));\nCREATE TABLE raster_scalar64"),
 ("locked INTEGER NOT NULL, opacity","locked INTEGER NOT NULL, clipping INTEGER NOT NULL, opacity"))

edit("🚪️io/🧩️composite-and-media/🦀️.rs",
 ("title: Some(title.into()), layers: vec![layer], assets })","title: Some(title.into()), canvas: semio_s_artifact_raster_raster_model::RasterCanvas::centered(image.width, image.height), guides: Vec::new(), layers: vec![layer], assets })"))
