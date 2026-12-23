//! 🖍️ Authored Draw forest entities, paint relationships and exact scalar words.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use crate::DrawingArtboard;
use crate::DrawingAttributes;
use crate::DrawingBooleanBody;
use crate::DrawingCircle;
use crate::DrawingEllipse;
use crate::DrawingGroupBody;
use crate::DrawingImageAsset;
use crate::DrawingImageBody;
use crate::DrawingLayerBase;
use crate::DrawingLayerNode;
use crate::DrawingLine;
use crate::DrawingPathBody;
use crate::DrawingPolygon;
use crate::DrawingRect;
use crate::DrawingShapeBody;
use crate::DrawingTextBody;
use crate::DrawingTraceBody;
use crate::FillStyle;
use crate::text_path::{DrawingTextPath,DrawingTextPathSide};
use crate::compositing::{DrawingCompositing,DrawingDropShadow,DrawingMask,DrawingMaskMode};
use crate::GradientStop;
use crate::PathSegment;
use crate::StrokeStyle;
use crate::snapshot::DrawingSnapshot;
use crate::fill_rule::FillRule;
use semio_framework_value::ValueError;
use semio_framework_value::ValueRefusalKind;
use crate::snapshot::retire_decoded_drawing_snapshot;
use store::sqlite_snapshot::{SqliteDatabase,SqliteRow,SqliteValue,SqliteSnapshotControl,SqliteSnapshotPhase,validate_sqlite_database_schema,artifact::{Cell,Projection,Reconstruction,FloatColumn,FloatRow,insert_ieee754}};
use std::collections::BTreeMap;
use crate::DrawingTransform;
use crate::DrawingTraceParams;
use crate::stroke::StrokeCap;
use crate::stroke::StrokeJoin;
use crate::stroke::StrokeAlignment;
use crate::stroke::StrokeArrowhead;
use crate::font_family::DrawingFontFamily;
use crate::typography::{DrawingTextTypography,TextAlignment};
use pack::snapshot::ArtifactDsl;
use store::os_store::serialization::{SnapshotReceivingOutcome, SnapshotReceivingOutput};
const SCHEMA:&str=include_str!("🗄️.sql");
fn ordinal(value:usize)->Result<i64,ValueError>{i64::try_from(value).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e.to_string()))}
fn scalar(p:&mut Projection<'_,'_>,value:f64)->Result<i64,ValueError>{insert_ieee754(p,"draw_scalar",&[Cell::Real(value)],&[FloatColumn::Binary64(1)])}
fn values(p:&mut Projection<'_,'_>,values:&[f64])->Result<Vec<Cell<'static>>,ValueError>{p.check_rows(values.len())?;values.iter().map(|v|scalar(p,*v).map(Cell::Integer)).collect()}
fn geometry(p:&mut Projection<'_,'_>,table:&str,id:i64,v:&[f64])->Result<(),ValueError>{let cells=values(p,v)?;p.insert_key(table,id,&cells)}
fn fill_id(layer:i64,target:&str)->Result<i64,ValueError>{layer.checked_mul(2).and_then(|id|id.checked_add(i64::from(target=="stroke"))).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Draw fill identity"))}
fn filled(p:&mut Projection<'_,'_>,layer:i64,target:&'static str,fill:&FillStyle)->Result<(),ValueError>{
 let id=fill_id(layer,target)?;let kind=match fill{FillStyle::Solid{..}=>"solid",FillStyle::LinearGradient{..}=>"linearGradient",FillStyle::RadialGradient{..}=>"radialGradient",FillStyle::ConicGradient{..}=>"conicGradient",FillStyle::Pattern{..}=>"pattern"};p.insert_key("draw_fill",id,&[Cell::Integer(layer),Cell::Text(target),Cell::Text(kind)])?;
 let stops=match fill{FillStyle::Solid{color}=>{geometry(p,"draw_fill_solid",id,color)?;None},FillStyle::LinearGradient{x1,y1,x2,y2,stops}=>{geometry(p,"draw_fill_linear",id,&[*x1,*y1,*x2,*y2])?;Some(stops)},FillStyle::RadialGradient{cx,cy,r,stops}=>{geometry(p,"draw_fill_radial",id,&[*cx,*cy,*r])?;Some(stops)},FillStyle::ConicGradient{cx,cy,angle,stops}=>{geometry(p,"draw_fill_conic",id,&[*cx,*cy,*angle])?;Some(stops)},FillStyle::Pattern{asset,width,height,transform}=>{let mut row=vec![Cell::PagedText(asset)];row.extend(values(p,&[*width,*height])?);row.extend(values(p,transform)?);p.insert_key("draw_fill_pattern",id,&row)?;None}};
 if let Some(stops)=stops{p.check_rows(stops.len())?;for(i,v)in stops.iter().enumerate(){let mut row=vec![Cell::Integer(id),Cell::Integer(ordinal(i)?)];row.extend(values(p,&[v.offset,v.color[0],v.color[1],v.color[2],v.color[3]])?);p.insert("draw_gradient_stop",&row)?;}}
 Ok(())
}
fn paint(p:&mut Projection<'_,'_>,id:i64,a:&DrawingAttributes)->Result<(),ValueError>{
 if let Some(fill)=&a.fill{filled(p,id,"fill",fill)?;}
 if let Some(fill)=a.stroke.as_ref().and_then(|v|v.paint.as_ref()){filled(p,id,"stroke",fill)?;}
 if let Some(v)=&a.compositing{let blur=match v.blur{Some(value)=>Cell::Integer(scalar(p,value)?),None=>Cell::Null};p.insert_key("draw_compositing",id,&[blur])?;if let Some(mask)=&v.mask{p.insert_key("draw_mask",id,&[Cell::Text(mask.mode.as_str()),mask.source.as_ref().map(|v|Cell::PagedText(v)).unwrap_or(Cell::Null)])?;}if let Some(shadow)=&v.shadow{geometry(p,"draw_shadow",id,&[shadow.dx,shadow.dy,shadow.blur,shadow.color[0],shadow.color[1],shadow.color[2],shadow.color[3]])?;}}
 if let Some(v)=&a.stroke{let mut row=values(p,&[v.color[0],v.color[1],v.color[2],v.color[3],v.width])?;row.extend([Cell::Text(v.cap.as_str()),Cell::Text(v.join.as_str()),Cell::Integer(i64::from(v.dash.is_some()))]);for word in [v.miter_limit,v.dash_offset]{row.push(match word{Some(value)=>Cell::Integer(scalar(p,value)?),None=>Cell::Null});}for name in [v.align.map(StrokeAlignment::as_str),v.start_arrow.map(StrokeArrowhead::as_str),v.end_arrow.map(StrokeArrowhead::as_str)]{row.push(name.map_or(Cell::Null,Cell::Text));}p.insert_key("draw_stroke",id,&row)?;if let Some(dash)=&v.dash{p.check_rows(dash.len())?;for(i,value)in dash.iter().enumerate(){let value=scalar(p,*value)?;p.insert("draw_stroke_dash",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::Integer(value)])?;}}}
 Ok(())
}
fn base(node:&DrawingLayerNode)->&DrawingLayerBase{match node{DrawingLayerNode::Shape(v)=>&v.base,DrawingLayerNode::Path(v)=>&v.base,DrawingLayerNode::Text(v)=>&v.base,DrawingLayerNode::Image(v)=>&v.base,DrawingLayerNode::Group(v)=>&v.base,DrawingLayerNode::Boolean(v)=>&v.base,DrawingLayerNode::Trace(v)=>&v.base}}
fn kind(node:&DrawingLayerNode)->&'static str{match node{DrawingLayerNode::Shape(_)=>"shape",DrawingLayerNode::Path(_)=>"path",DrawingLayerNode::Text(_)=>"text",DrawingLayerNode::Image(_)=>"image",DrawingLayerNode::Group(_)=>"group",DrawingLayerNode::Boolean(_)=>"boolean",DrawingLayerNode::Trace(_)=>"trace"}}
fn project(s:&DrawingSnapshot,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{
 let mut p=Projection::new(SCHEMA,control)?;p.insert_key("draw_document",1,&[Cell::PagedText(&s.schema),Cell::PagedText(&s.id),s.title.as_ref().map(|v|Cell::PagedText(v)).unwrap_or(Cell::Null)])?;
 if let Some(v)=&s.artboard{geometry(&mut p,"draw_artboard",1,&[v.width,v.height])?;}
 p.check_rows(s.assets.len())?;for(i,(key,v))in s.assets.iter().enumerate(){
  if u64::from(v.width)*u64::from(v.height)!=v.samples.len() as u64{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw image sample count"));}
  p.check_rows(v.samples.len())?;let asset=p.insert("draw_asset",&[Cell::Integer(1),Cell::Integer(ordinal(i)?),Cell::PagedText(key),Cell::Integer(i64::from(v.width)),Cell::Integer(i64::from(v.height))])?;
  for(index,sample)in v.samples.iter().enumerate(){p.insert("draw_asset_sample",&[Cell::Integer(asset),Cell::Integer(ordinal(index)?),Cell::Integer(i64::from(sample[0])),Cell::Integer(i64::from(sample[1])),Cell::Integer(i64::from(sample[2])),Cell::Integer(i64::from(sample[3]))])?;}
 }
 p.check_rows(s.layers.len())?;let mut pending=Vec::new();for(i,node)in s.layers.iter().enumerate().rev(){pending.push((node,None,i));}
 while let Some((node,parent,i))=pending.pop(){p.checkpoint()?;let b=base(node);let opacity=scalar(&mut p,b.opacity)?;let id=p.insert("draw_layer",&[if parent.is_none(){Cell::Integer(1)}else{Cell::Null},parent.map(Cell::Integer).unwrap_or(Cell::Null),Cell::Integer(ordinal(i)?),Cell::Text(kind(node)),Cell::PagedText(&b.id),Cell::PagedText(&b.name),Cell::Integer(i64::from(b.visible)),Cell::Integer(i64::from(b.locked)),Cell::Integer(opacity),Cell::PagedText(&b.blend_mode),Cell::Text(b.attributes.fill_rule.as_str())])?;
 let t=&b.transform;geometry(&mut p,"draw_transform",id,&[t.x,t.y,t.scale_x,t.scale_y,t.shear,t.rotation])?;paint(&mut p,id,&b.attributes)?;
 match node{
  DrawingLayerNode::Shape(v)=>{p.insert_key("draw_shape",id,&[Cell::PagedText(&v.shape_kind)])?;if let Some(v)=&v.rect{geometry(&mut p,"draw_rect",id,&[v.x,v.y,v.width,v.height])?;}if let Some(v)=&v.ellipse{geometry(&mut p,"draw_ellipse",id,&[v.cx,v.cy,v.rx,v.ry])?;}if let Some(v)=&v.circle{geometry(&mut p,"draw_circle",id,&[v.cx,v.cy,v.r])?;}if let Some(v)=&v.line{geometry(&mut p,"draw_line",id,&[v.x1,v.y1,v.x2,v.y2])?;}if let Some(v)=&v.polygon{p.insert_key("draw_polygon",id,&[])?;p.check_rows(v.points.len())?;for(i,v)in v.points.iter().enumerate(){let mut row=vec![Cell::Integer(id),Cell::Integer(ordinal(i)?)];row.extend(values(&mut p,v)?);p.insert("draw_polygon_point",&row)?;}}},
  DrawingLayerNode::Path(v)=>{p.insert_key("draw_path",id,&[])?;p.check_rows(v.segments.len())?;for(i,v)in v.segments.iter().enumerate(){let(kind,to)=match v{PathSegment::Move{to}=>("move",Some(to)),PathSegment::Line{to}=>("line",Some(to)),PathSegment::Quad{to,..}=>("quad",Some(to)),PathSegment::Cubic{to,..}=>("cubic",Some(to)),PathSegment::Arc{to,..}=>("arc",Some(to)),PathSegment::Close=>("close",None)};let key=p.insert("draw_segment",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::Text(kind)])?;if let Some(to)=to{geometry(&mut p,"draw_segment_to",key,to)?;}match v{PathSegment::Quad{ctrl,..}=>geometry(&mut p,"draw_segment_quad",key,ctrl)?,PathSegment::Cubic{ctrl1,ctrl2,..}=>geometry(&mut p,"draw_segment_cubic",key,&[ctrl1[0],ctrl1[1],ctrl2[0],ctrl2[1]])?,PathSegment::Arc{rx,ry,rotation,large_arc,sweep,..}=>{let mut row=values(&mut p,&[*rx,*ry,*rotation])?;row.extend([Cell::Integer(i64::from(*large_arc)),Cell::Integer(i64::from(*sweep))]);p.insert_key("draw_segment_arc",key,&row)?;},PathSegment::Move{..}|PathSegment::Line{..}|PathSegment::Close=>{}}}},
  DrawingLayerNode::Text(v)=>{let x=scalar(&mut p,v.x)?;let y=scalar(&mut p,v.y)?;let size=scalar(&mut p,v.size)?;let mut row=vec![Cell::Integer(x),Cell::Integer(y),Cell::PagedText(&v.content),Cell::Integer(size),Cell::Text(v.font_family.as_str()),v.typography.and_then(|t|t.align).map_or(Cell::Null,|align|Cell::Text(align.as_str()))];for word in v.typography.map_or([None;3],|t|[t.box_width,t.line_height,t.letter_spacing]){row.push(match word{Some(value)=>Cell::Integer(scalar(&mut p,value)?),None=>Cell::Null});}row.push(v.typography.and_then(|t|t.italic).map_or(Cell::Null,|italic|Cell::Integer(i64::from(italic))));p.insert_key("draw_text",id,&row)?;if let Some(path)=&v.path{let start=scalar(&mut p,path.start_offset)?;p.insert_key("draw_text_path",id,&[Cell::PagedText(&path.layer_id),Cell::Integer(start),Cell::Text(path.side.as_str())])?;}},
  DrawingLayerNode::Image(v)=>{let width=scalar(&mut p,v.width)?;let height=scalar(&mut p,v.height)?;let mut crop=[Cell::Null,Cell::Null,Cell::Null,Cell::Null];if let Some(value)=v.crop{for(cell,word)in crop.iter_mut().zip(value.rectangle()){*cell=Cell::Integer(scalar(&mut p,word)?);}}let[x,y,w,h]=crop;p.insert_key("draw_image",id,&[Cell::PagedText(&v.image_key),Cell::Integer(width),Cell::Integer(height),x,y,w,h])?;},
  DrawingLayerNode::Group(v)=>{p.insert_key("draw_group",id,&[Cell::Integer(i64::from(v.isolation))])?;p.check_rows(pending.len().checked_add(v.children.len()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Draw frontier overflow"))?)?;for(i,child)in v.children.iter().enumerate().rev(){pending.push((child,Some(id),i));}},
  DrawingLayerNode::Boolean(v)=>{p.insert_key("draw_boolean",id,&[Cell::PagedText(&v.operation)])?;p.check_rows(v.children.len())?;for(i,v)in v.children.iter().enumerate(){p.insert("draw_boolean_child",&[Cell::Integer(id),Cell::Integer(ordinal(i)?),Cell::PagedText(v)])?;}},
  DrawingLayerNode::Trace(v)=>{let threshold=scalar(&mut p,v.params.threshold)?;let simplify=scalar(&mut p,v.params.simplify_epsilon)?;p.insert_key("draw_trace",id,&[Cell::PagedText(&v.source_key),Cell::Integer(threshold),Cell::Integer(simplify)])?;}
 }
 }
 p.finish()
}
const TABLES:[(&str,usize);39]=[("draw_document",4),("draw_scalar",4),("draw_artboard",3),("draw_asset",6),("draw_asset_sample",7),("draw_layer",12),("draw_transform",7),("draw_shape",2),("draw_rect",5),("draw_ellipse",5),("draw_circle",4),("draw_line",5),("draw_polygon",1),("draw_polygon_point",5),("draw_path",1),("draw_segment",4),("draw_segment_to",3),("draw_segment_quad",3),("draw_segment_cubic",5),("draw_segment_arc",6),("draw_text",11),("draw_image",8),("draw_group",2),("draw_boolean",2),("draw_boolean_child",4),("draw_trace",4),("draw_fill",4),("draw_fill_conic",4),("draw_fill_pattern",10),("draw_fill_solid",5),("draw_fill_linear",5),("draw_fill_radial",4),("draw_gradient_stop",8),("draw_stroke",14),("draw_stroke_dash",4),("draw_compositing",2),("draw_mask",3),("draw_shadow",8),("draw_text_path",4)];
struct Reader<'a,'c,'p>{rows:BTreeMap<&'static str,BTreeMap<i64,&'a SqliteRow>>,groups:BTreeMap<(&'static str,usize),BTreeMap<i64,Vec<&'a SqliteRow>>>,control:&'c mut SqliteSnapshotControl<'p>}
impl<'a,'c,'p> Reader<'a,'c,'p>{
 fn new(database:&'a SqliteDatabase,control:&'c mut SqliteSnapshotControl<'p>)->Result<Self,ValueError>{control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;validate_sqlite_database_schema(database,SCHEMA,control.limits())?;let mut rows=BTreeMap::new();for(name,count)in TABLES{let mut map=BTreeMap::new();for(i,row)in database.table(name)?.rows.iter().enumerate(){if row.rowid<=0||row.values.len()!=count||row.integer(0)?!=row.rowid||map.insert(row.rowid,row).is_some(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw row identity or fields"));}if i%256==0{control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,i,0)?;}}rows.insert(name,map);}Ok(Self{rows,groups:BTreeMap::new(),control})}
 fn has(&self,table:&str,id:i64)->bool{self.rows.get(table).is_some_and(|v|v.contains_key(&id))}
 fn take(&mut self,table:&str,id:i64)->Result<&'a SqliteRow,ValueError>{self.rows.get_mut(table).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"unknown Draw table"))?.remove(&id).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"dangling or multiply owned Draw entity"))}
 fn text(&mut self,row:&SqliteRow,index:usize)->Result<semio_framework_value::paged::PagedUtf8<{usize::MAX}>,ValueError>{Reconstruction::new(self.control)?.paged_text(row.text(index)?)}
 fn null(row:&SqliteRow,index:usize)->Result<bool,ValueError>{Ok(row.values.get(index).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Draw column"))?==&SqliteValue::Null)}
 fn optional_text(&mut self,row:&SqliteRow,index:usize)->Result<Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>,ValueError>{if Self::null(row,index)?{Ok(None)}else{self.text(row,index).map(Some)}}
 fn boolean(row:&SqliteRow,index:usize)->Result<bool,ValueError>{match row.integer(index)?{0=>Ok(false),1=>Ok(true),_=>Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw boolean"))}}
 fn unsigned(row:&SqliteRow,index:usize)->Result<u32,ValueError>{u32::try_from(row.integer(index)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e.to_string()))}
 fn real(&mut self,row:&SqliteRow,index:usize)->Result<f64,ValueError>{let row=self.take("draw_scalar",row.integer(index)?)?;Reconstruction::new(self.control)?.scalar()?;FloatRow::new(row,&[FloatColumn::Binary64(1)])?.real(1)}
 fn vector<const N:usize>(&mut self,row:&SqliteRow,start:usize)->Result<[f64;N],ValueError>{let mut values=[0.0;N];for(i,value)in values.iter_mut().enumerate(){*value=self.real(row,start+i)?;}Ok(values)}
 fn list(&mut self,table:&'static str,parent:i64,index:usize,order:usize)->Result<Vec<&'a SqliteRow>,ValueError>{let key=(table,index);if !self.groups.contains_key(&key){let mut groups=BTreeMap::<i64,Vec<&SqliteRow>>::new();let source=self.rows.get(table).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"unknown Draw table"))?;self.control.check_rows(source.len())?;for(i,row)in source.values().enumerate(){if !Self::null(row,index)?{groups.entry(row.integer(index)?).or_default().push(*row);}if i%256==0{self.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,i,source.len())?;}}self.groups.insert(key,groups);}let source=self.groups.get_mut(&key).unwrap().remove(&parent).unwrap_or_default();let mut sorted=BTreeMap::new();for row in source{let order=row.integer(order)?;if order<0||sorted.insert(order,row).is_some(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw duplicate or negative order"));}}let mut values=Vec::new();for(i,(order,row))in sorted.into_iter().enumerate(){if order!=ordinal(i)?{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw relationship order must be contiguous"));}self.take(table,row.rowid)?;values.push(row);if i%256==0{self.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,i,0)?;}}Ok(values)}
 fn filled(&mut self,layer:i64,target:&str)->Result<Option<FillStyle>,ValueError>{
  let id=fill_id(layer,target)?;if !self.has("draw_fill",id){return Ok(None);}let row=self.take("draw_fill",id)?;if row.integer(1)?!=layer||row.text(2)?!=target{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw fill owner"));}let kind=row.text(3)?;
  Ok(Some(match kind{"solid"=>{let v=self.take("draw_fill_solid",id)?;FillStyle::Solid{color:self.vector(v,1)?}},"linearGradient"|"radialGradient"|"conicGradient"=>{let mut stops=semio_framework_value_persistent::list::PagedList::<GradientStop,{usize::MAX}>::default();for row in self.list("draw_gradient_stop",id,1,2)?{stops.push(GradientStop{offset:self.real(row,3)?,color:self.vector(row,4)?});}match kind{"linearGradient"=>{let v=self.take("draw_fill_linear",id)?;FillStyle::LinearGradient{x1:self.real(v,1)?,y1:self.real(v,2)?,x2:self.real(v,3)?,y2:self.real(v,4)?,stops}},"radialGradient"=>{let v=self.take("draw_fill_radial",id)?;FillStyle::RadialGradient{cx:self.real(v,1)?,cy:self.real(v,2)?,r:self.real(v,3)?,stops}},_=>{let v=self.take("draw_fill_conic",id)?;FillStyle::ConicGradient{cx:self.real(v,1)?,cy:self.real(v,2)?,angle:self.real(v,3)?,stops}}}},"pattern"=>{let v=self.take("draw_fill_pattern",id)?;FillStyle::Pattern{asset:self.text(v,1)?,width:self.real(v,2)?,height:self.real(v,3)?,transform:self.vector(v,4)?}},_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw fill variant"))}))
 }
 fn compositing(&mut self,id:i64)->Result<Option<DrawingCompositing>,ValueError>{
  if !self.has("draw_compositing",id){return Ok(None);}let row=self.take("draw_compositing",id)?;let blur=if Self::null(row,1)?{None}else{Some(self.real(row,1)?)};
  let mask=if self.has("draw_mask",id){let row=self.take("draw_mask",id)?;Some(DrawingMask{mode:DrawingMaskMode::parse(row.text(1)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e))?,source:self.optional_text(row,2)?})}else{None};
  let shadow=if self.has("draw_shadow",id){let row=self.take("draw_shadow",id)?;Some(DrawingDropShadow{dx:self.real(row,1)?,dy:self.real(row,2)?,blur:self.real(row,3)?,color:self.vector(row,4)?})}else{None};
  Ok(Some(DrawingCompositing{mask,blur,shadow}))
 }
 fn attributes(&mut self,id:i64,rule:&str)->Result<DrawingAttributes,ValueError>{let fill_rule=FillRule::parse(rule).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e))?;let fill=self.filled(id,"fill")?;let stroke=if self.has("draw_stroke",id){let row=self.take("draw_stroke",id)?;let dash=if Self::boolean(row,8)?{let mut values=semio_framework_value_persistent::list::PagedList::<f64,{usize::MAX}>::default();for row in self.list("draw_stroke_dash",id,1,2)?{values.push(self.real(row,3)?);}Some(values)}else{None};let miter_limit=if Self::null(row,9)?{None}else{Some(self.real(row,9)?)};let dash_offset=if Self::null(row,10)?{None}else{Some(self.real(row,10)?)};let invalid=|message:&str|ValueError::new(ValueRefusalKind::InvalidValue,message);let align=if Self::null(row,11)?{None}else{Some(StrokeAlignment::parse(row.text(11)?).map_err(invalid)?)};let start_arrow=if Self::null(row,12)?{None}else{Some(StrokeArrowhead::parse(row.text(12)?).map_err(invalid)?)};let end_arrow=if Self::null(row,13)?{None}else{Some(StrokeArrowhead::parse(row.text(13)?).map_err(invalid)?)};Some(StrokeStyle{miter_limit,dash_offset,align,start_arrow,end_arrow,color:self.vector(row,1)?,width:self.real(row,5)?,cap:StrokeCap::parse(row.text(6)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e))?,join:StrokeJoin::parse(row.text(7)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e))?,dash,paint:self.filled(id,"stroke")?})}else{None};Ok(DrawingAttributes{fill_rule,fill,stroke,compositing:self.compositing(id)?})}
 fn base(&mut self,row:&SqliteRow)->Result<DrawingLayerBase,ValueError>{if Self::null(row,1)?==Self::null(row,2)?{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw ambiguous forest owner"));}let t=self.take("draw_transform",row.rowid)?;Ok(DrawingLayerBase{id:self.text(row,5)?,name:self.text(row,6)?,visible:Self::boolean(row,7)?,locked:Self::boolean(row,8)?,opacity:self.real(row,9)?,blend_mode:self.text(row,10)?,transform:DrawingTransform{x:self.real(t,1)?,y:self.real(t,2)?,scale_x:self.real(t,3)?,scale_y:self.real(t,4)?,shear:self.real(t,5)?,rotation:self.real(t,6)?},attributes:self.attributes(row.rowid,row.text(11)?)?})}
 fn leaf(&mut self,row:&SqliteRow)->Result<DrawingLayerNode,ValueError>{let id=row.rowid;let base=self.base(row)?;Ok(match row.text(4)?{
  "shape"=>{let v=self.take("draw_shape",id)?;let shape_kind=self.text(v,1)?;let rect=if self.has("draw_rect",id){let v=self.take("draw_rect",id)?;Some(DrawingRect{x:self.real(v,1)?,y:self.real(v,2)?,width:self.real(v,3)?,height:self.real(v,4)?})}else{None};let ellipse=if self.has("draw_ellipse",id){let v=self.take("draw_ellipse",id)?;Some(DrawingEllipse{cx:self.real(v,1)?,cy:self.real(v,2)?,rx:self.real(v,3)?,ry:self.real(v,4)?})}else{None};let circle=if self.has("draw_circle",id){let v=self.take("draw_circle",id)?;Some(DrawingCircle{cx:self.real(v,1)?,cy:self.real(v,2)?,r:self.real(v,3)?})}else{None};let line=if self.has("draw_line",id){let v=self.take("draw_line",id)?;Some(DrawingLine{x1:self.real(v,1)?,y1:self.real(v,2)?,x2:self.real(v,3)?,y2:self.real(v,4)?})}else{None};let polygon=if self.has("draw_polygon",id){self.take("draw_polygon",id)?;let mut points=semio_framework_value_persistent::list::PagedList::<[f64;2],{usize::MAX}>::default();for v in self.list("draw_polygon_point",id,1,2)?{points.push(self.vector(v,3)?);}Some(DrawingPolygon{points})}else{None};DrawingLayerNode::Shape(DrawingShapeBody{base,shape_kind,rect,ellipse,circle,line,polygon})},
  "path"=>{self.take("draw_path",id)?;let mut segments=semio_framework_value_persistent::list::PagedList::<PathSegment,{usize::MAX}>::default();for row in self.list("draw_segment",id,1,2)?{let key=row.rowid;let kind=row.text(3)?;let to=if kind=="close"{[0.0;2]}else{let v=self.take("draw_segment_to",key)?;self.vector(v,1)?};segments.push(match kind{"move"=>PathSegment::Move{to},"line"=>PathSegment::Line{to},"quad"=>{let v=self.take("draw_segment_quad",key)?;PathSegment::Quad{ctrl:self.vector(v,1)?,to}},"cubic"=>{let v=self.take("draw_segment_cubic",key)?;PathSegment::Cubic{ctrl1:self.vector(v,1)?,ctrl2:self.vector(v,3)?,to}},"arc"=>{let v=self.take("draw_segment_arc",key)?;PathSegment::Arc{rx:self.real(v,1)?,ry:self.real(v,2)?,rotation:self.real(v,3)?,large_arc:Self::boolean(v,4)?,sweep:Self::boolean(v,5)?,to}},"close"=>PathSegment::Close,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw segment variant"))});}DrawingLayerNode::Path(DrawingPathBody{base,segments})},
  "text"=>{let v=self.take("draw_text",id)?;DrawingLayerNode::Text(DrawingTextBody{base,x:self.real(v,1)?,y:self.real(v,2)?,content:self.text(v,3)?,size:self.real(v,4)?,font_family:DrawingFontFamily::parse(v.text(5)?).map_err(|message|ValueError::new(ValueRefusalKind::InvalidValue,message))?,typography:{let align=if Self::null(v,6)?{None}else{Some(TextAlignment::parse(v.text(6)?).map_err(|message|ValueError::new(ValueRefusalKind::InvalidValue,message))?)};let box_width=if Self::null(v,7)?{None}else{Some(self.real(v,7)?)};let line_height=if Self::null(v,8)?{None}else{Some(self.real(v,8)?)};let letter_spacing=if Self::null(v,9)?{None}else{Some(self.real(v,9)?)};let italic=if Self::null(v,10)?{None}else{Some(Self::boolean(v,10)?)};let typography=DrawingTextTypography{align,box_width,line_height,letter_spacing,italic};(typography!=DrawingTextTypography::default()).then_some(typography)},path:if self.has("draw_text_path",id){let v=self.take("draw_text_path",id)?;Some(DrawingTextPath{layer_id:self.text(v,1)?,start_offset:self.real(v,2)?,side:DrawingTextPathSide::parse(v.text(3)?).map_err(|message|ValueError::new(ValueRefusalKind::InvalidValue,message))?})}else{None}})},
  "image"=>{let v=self.take("draw_image",id)?;let crop=if Self::null(v,4)?{None}else{Some(crate::image_crop::DrawingImageCrop{x:self.real(v,4)?,y:self.real(v,5)?,width:self.real(v,6)?,height:self.real(v,7)?})};DrawingLayerNode::Image(DrawingImageBody{base,image_key:self.text(v,1)?,width:self.real(v,2)?,height:self.real(v,3)?,crop})},
  "group"=>{let v=self.take("draw_group",id)?;DrawingLayerNode::Group(DrawingGroupBody{base,isolation:Self::boolean(v,1)?,children:Default::default()})},
  "boolean"=>{let v=self.take("draw_boolean",id)?;let operation=self.text(v,1)?;let mut children=semio_framework_value_persistent::list::PagedList::<semio_framework_value::paged::PagedUtf8<{usize::MAX}>,{usize::MAX}>::default();for v in self.list("draw_boolean_child",id,1,2)?{children.push(self.text(v,3)?);}DrawingLayerNode::Boolean(DrawingBooleanBody{base,operation,children})},
  "trace"=>{let v=self.take("draw_trace",id)?;DrawingLayerNode::Trace(DrawingTraceBody{base,source_key:self.text(v,1)?,params:DrawingTraceParams{threshold:self.real(v,2)?,simplify_epsilon:self.real(v,3)?}})},_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw layer variant"))})}
}
struct Forest(BTreeMap<i64,DrawingLayerNode>);
impl Drop for Forest{fn drop(&mut self){while let Some((_,node))=self.0.pop_last(){retire_decoded_drawing_snapshot(DrawingSnapshot{layers:vec![node].into(),artboard:None,..DrawingSnapshot::default()});}}}
fn reconstruct(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<DrawingSnapshot,ValueError>{
 let mut r=Reader::new(database,control)?;let document=r.take("draw_document",1)?;let mut s=DrawingSnapshot{schema:r.text(document,1)?,id:r.text(document,2)?,title:r.optional_text(document,3)?,layers:Default::default(),assets:Default::default(),artboard:None};if r.has("draw_artboard",1){let row=r.take("draw_artboard",1)?;s.artboard=Some(DrawingArtboard{width:r.real(row,1)?,height:r.real(row,2)?});}
 for row in r.list("draw_asset",1,1,2)?{let key=r.text(row,3)?;if s.assets.last_key_value().is_some_and(|(v,_)|v>=&key){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw asset keys must be strictly ordered"));}let width=Reader::unsigned(row,4)?;let height=Reader::unsigned(row,5)?;let rows=r.list("draw_asset_sample",row.rowid,1,2)?;
  if u64::from(width)*u64::from(height)!=rows.len() as u64{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw image sample count"));}
  let mut samples=semio_framework_value_persistent::list::PagedList::<[u8;4],{usize::MAX}>::default();
  for row in rows{let mut sample=[0u8;4];for(index,component)in sample.iter_mut().enumerate(){*component=u8::try_from(row.integer(index+3)?).map_err(|e|ValueError::new(ValueRefusalKind::InvalidValue,e.to_string()))?;Reconstruction::new(r.control)?.scalar()?;}
   while !samples.has_reserved_slot(){let bytes=samples.next_allocation_bytes().map_err(ValueError::from)?;r.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,0)?;r.control.admit_allocation_bytes(bytes)?;samples.reserve_one_cold(bytes).map_err(|error|ValueError::from(error.refusal()))?;}
   samples.push_reserved(sample).map_err(|_|ValueError::new(ValueRefusalKind::InvariantViolated,"Draw sample reserved slot"))?;
  }
  s.assets.insert(key,DrawingImageAsset{width,height,samples});}
 enum Task<'a>{Node(&'a SqliteRow),Group(i64,Vec<i64>)}
 let roots=r.list("draw_layer",1,1,3)?;let root_ids=roots.iter().map(|v|v.rowid).collect::<Vec<_>>();let mut pending=Vec::new();for row in roots.into_iter().rev(){pending.push(Task::Node(row));}let mut forest=Forest(BTreeMap::new());
 while let Some(task)=pending.pop(){r.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,0)?;match task{Task::Node(row)=>{let node=r.leaf(row)?;forest.0.insert(row.rowid,node);if row.text(4)?=="group"{let children=r.list("draw_layer",row.rowid,2,3)?;r.control.check_rows(pending.len().checked_add(children.len()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Draw frontier overflow"))?)?;let ids=children.iter().map(|v|v.rowid).collect();pending.push(Task::Group(row.rowid,ids));for row in children.into_iter().rev(){pending.push(Task::Node(row));}}},Task::Group(id,children)=>{let mut node=forest.0.remove(&id).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Draw group owner"))?;let DrawingLayerNode::Group(ref mut group)=node else{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"Draw group discriminant"))};for child in children{group.children.push(forest.0.remove(&child).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Draw child owner"))?);}forest.0.insert(id,node);}}}
 if r.rows.values().any(|v|!v.is_empty()){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"orphan Draw entities"));}r.control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?;for id in root_ids{s.layers.push(forest.0.remove(&id).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Draw root owner"))?);}if !forest.0.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"unowned Draw layer"));}Ok(s)
}
impl store::os_store::serialization::ArtifactSqliteSnapshotHost for DrawingSnapshot{
 
 
 
 fn retire_sqlite_snapshot(self){retire_decoded_drawing_snapshot(self)}
 fn decode_sqlite_snapshot_native(
  payload: &store::io_schema::IoPayload,
  control: &mut SqliteSnapshotControl<'_>,
  native_owner: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,
  output: &mut Option<SnapshotReceivingOutput<Self>>,
 ) -> SnapshotReceivingOutcome {
  store::decode_sqlite_snapshot_record_native(
   payload, <Self as ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(),
   &mut |record, snapshot, native| {
    *snapshot = Some(Self::__dsl_from_record_controlled(record, native)?);
    Ok(())
   },
   control, native_owner, output,
  )
 }
 fn encode_sqlite_snapshot_native(
  &self,
  encoding: store::sqlite_snapshot::SnapshotEncoding,
  control: &mut SqliteSnapshotControl<'_>,
  native_owner: &mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,
  output: &mut Option<SnapshotReceivingOutput<store::io_schema::IoPayload>>,
 ) -> SnapshotReceivingOutcome {
  store::encode_sqlite_snapshot_record_native(
   encoding, <Self as ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(),
   &mut |native| self.__dsl_to_record_controlled(native), control, native_owner, output,
  )
 }
 fn validate_sqlite_snapshot_subset(&self,dialect:&semio_framework_artifact_reference::ArtifactDialect,database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->store::io_schema::IoResult<()>{if dialect.artifact_kind!="s.draw.drawing"||dialect.standard!="1"||dialect.subset!="*"{return Err(store::io_schema::IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner,"Draw does not own the declared semantic subset")))}validate_sqlite_database_schema(database,SCHEMA,control.limits()).map_err(store::io_schema::IoError::from_value_error)?;Ok(store::io_schema::IoOutcome::clean(()))}
}
impl pack::snapshot::ArtifactSqliteSnapshot for DrawingSnapshot {
const SQLITE_SCHEMA:&'static str=SCHEMA;
fn to_sqlite_database(&self,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{project(self,control)}
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{reconstruct(database,control)}
}

