//! 📽️ Admitted Presentation owners and explicit reuse of persisted Document block types.
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use crate::schema::snapshot::{SemioPresentationSnapshot, SlideShape, SlideFrame, SlidePictureImage, PlaceholderKind, STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_base::io::sqlite::snapshot::native_decoding::{self as native,workspace};
use semio_s_artifact_stdio_semio_document::io::sqlite::snapshot::native_decoding as document_native;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use store::sqlite_snapshot::{SqliteSnapshotControl,SqliteDatabaseLimits};
/// 🛬️ Separates complete SQL cells from the same caller's actual native allocation backing.
pub(crate)fn decode(payload:&store::io::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>,output:&mut Option<native::Output<SemioPresentationSnapshot>>)->native::Outcome{
 if let Err(error)=crate::io::sqlite::snapshot::admit_layout(control.limits()){return native::refused(error)}
 native::decode_receiving(payload,STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA,control,native_owner,output,empty,|body,output,decoder,limits|match body{native::Body::Binary(body)=>binary_into(output,body,decoder,limits),native::Body::Text(body)=>document_into(output,body,decoder,limits)})
}
fn f64(reader:&mut store::ByteReader<'_>)->Result<f64,ValueError>{reader.read_f64_le().map_err(|error|ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))}





/// ⬟️ Creates a zero-heap placeholder shape that is replaced by its authored variant before any field is copied.
fn empty_shape()->SlideShape{SlideShape::Placeholder{frame:SlideFrame::default(),kind:PlaceholderKind::Title,blocks:Vec::new()}}
/// 🔘️ Fills one optional text field in its original slot from borrowed binary octets.
fn option_into(output:&mut Option<String>,reader:&mut store::ByteReader<'_>,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{match reader.read_u8().map_err(|error|ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))?{0=>Ok(()),1=>{*output=Some(String::new());native::reader_text_into(output.as_mut().unwrap(),reader,control)},_=>Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid Presentation native optional presence"))}}
/// 🧩️ Fills the retained presentation root from borrowed binary octets, inserting every master, layout, slide and shape before its fields.
pub fn binary_into(output:&mut SemioPresentationSnapshot,body:&[u8],control:&mut NativeDecodeControl<'_>,limits:SqliteDatabaseLimits)->Result<(),ValueError>{semio_s_artifact_stdio_semio_base::io::sqlite::snapshot::native_decoding::record_binary_into(output,body,control,limits)}

fn number_text(value:&str,control:&mut NativeDecodeControl<'_>)->Result<f64,ValueError>{control.scoped_stage(|control|{control.begin_stage(value.len())?;for _ in value.bytes(){control.step()?;}value.parse::<u64>().map(f64::from_bits).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"invalid Presentation native IEEE unsigned64 word"))})}
fn frame_text(value:&str,control:&mut NativeDecodeControl<'_>)->Result<SlideFrame,ValueError>{let[origin,width,height]=native::record(value,control)?;let[x,y]=native::record(origin,control)?;Ok(SlideFrame{origin:SemioPoint2{x:number_text(x,control)?,y:number_text(y,control)?},width:number_text(width,control)?,height:number_text(height,control)?})}



/// ☑️ Fills one optional hexadecimal text field in its original slot.
fn optional_text_into(output:&mut Option<String>,value:&str,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{if value=="[0]"{return Ok(())}let[tag,value]=native::record(value,control)?;if tag!="1"{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid Presentation native optional presence"))}*output=Some(String::new());native::hex_text_into(output.as_mut().unwrap(),value,control)}
/// 🪧️ Selects each text placeholder kind in its retained slot before copying a custom value.
fn placeholder_text_into(output:&mut PlaceholderKind,value:&str,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{match value{"T"=>*output=PlaceholderKind::Title,"S"=>*output=PlaceholderKind::Subtitle,"B"=>*output=PlaceholderKind::Body,"F"=>*output=PlaceholderKind::Footer,"N"=>*output=PlaceholderKind::SlideNumber,"D"=>*output=PlaceholderKind::DateTime,_=>{let value=value.strip_prefix('O').ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid Presentation native placeholder"))?;let[value]=native::record(value,control)?;*output=PlaceholderKind::Other{value:String::new()};let PlaceholderKind::Other{value:slot}=&mut *output else{unreachable!()};native::hex_text_into(slot,value,control)?;}}Ok(())}
/// 🔷️ Selects each text shape variant in its retained slot before copying its text, octets or children.
fn shape_text_into(output:&mut SlideShape,value:&str,control:&mut NativeDecodeControl<'_>,limits:SqliteDatabaseLimits,entities:&mut usize)->Result<(),ValueError>{native::entities(entities,1,limits)?;let(tag,value)=value.split_at_checked(1).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Presentation native shape tag missing"))?;let[frame,value]=native::record(value,control)?;let frame=frame_text(frame,control)?;match tag{
"X"=>{*output=SlideShape::TextBox{frame,blocks:Vec::new()};let SlideShape::TextBox{blocks,..}=&mut *output else{unreachable!()};document_native::blocks_text_into(blocks,value,control,limits,entities)?;},
"P"=>{let[asset_id,mime,bytes]=native::record(value,control)?;*output=SlideShape::Picture{frame,image:SlidePictureImage::default()};let SlideShape::Picture{image,..}=&mut *output else{unreachable!()};native::hex_text_into(&mut image.asset_id,asset_id,control)?;native::hex_text_into(&mut image.mime,mime,control)?;native::hex_bytes_into(&mut image.bytes,bytes,control)?;},
"T"=>{*output=SlideShape::Table{frame,rows:Vec::new()};let SlideShape::Table{rows,..}=&mut *output else{unreachable!()};native::text_list_into(rows,value,control,limits,entities,Default::default,|row,value,control,entities|native::text_list_into(&mut row.cells,value,control,limits,entities,Default::default,|cell,value,control,entities|document_native::blocks_text_into(&mut cell.blocks,value,control,limits,entities)))?;},"H"=>{let[kind_text,blocks_text]=native::record(value,control)?;*output=SlideShape::Placeholder{frame,kind:PlaceholderKind::Title,blocks:Vec::new()};let SlideShape::Placeholder{kind,blocks,..}=&mut *output else{unreachable!()};placeholder_text_into(kind,kind_text,control)?;document_native::blocks_text_into(blocks,blocks_text,control,limits,entities)?;},_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid Presentation native shape"))}Ok(())}
/// 🔠️ Fills a text shape list, inserting each shape before its variant is selected.
fn shapes_text_into(output:&mut Vec<SlideShape>,value:&str,control:&mut NativeDecodeControl<'_>,limits:SqliteDatabaseLimits,entities:&mut usize)->Result<(),ValueError>{native::text_list_into(output,value,control,limits,entities,empty_shape,|shape,value,control,entities|shape_text_into(shape,value,control,limits,entities))}
/// 📝️ Fills the retained presentation root from the borrowed document body, inserting every master, layout, slide and shape before its fields.
pub fn document_into(output:&mut SemioPresentationSnapshot,body:&str,control:&mut NativeDecodeControl<'_>,limits:SqliteDatabaseLimits)->Result<(),ValueError>{crate::io::sqlite::snapshot::admit_document(body,control,limits)?;let mut entities=0;native::entities(&mut entities,1,limits)?;let fields=native::fields(body,["schema","masters","layouts","slides"],control)?;let schema=fields[0].ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"Presentation native schema missing"))?;let masters=fields[1].unwrap_or("[]");let layouts=fields[2].unwrap_or("[]");let slides=fields[3].unwrap_or("[]");native::hex_text_into(&mut output.schema,schema,control)?;
 native::text_list_into(&mut output.masters,masters,control,limits,&mut entities,Default::default,|master,value,control,entities|{let[id,shapes]=native::record(value,control)?;native::hex_text_into(&mut master.id,id,control)?;shapes_text_into(&mut master.shapes,shapes,control,limits,entities)})?;
 native::text_list_into(&mut output.layouts,layouts,control,limits,&mut entities,Default::default,|layout,value,control,entities|{let[id,master_id,shapes]=native::record(value,control)?;native::hex_text_into(&mut layout.id,id,control)?;native::hex_text_into(&mut layout.master_id,master_id,control)?;shapes_text_into(&mut layout.shapes,shapes,control,limits,entities)})?;
 native::text_list_into(&mut output.slides,slides,control,limits,&mut entities,Default::default,|slide,value,control,entities|{let[id,layout_id,shapes,notes]=native::record(value,control)?;native::hex_text_into(&mut slide.id,id,control)?;optional_text_into(&mut slide.layout_id,layout_id,control)?;shapes_text_into(&mut slide.shapes,shapes,control,limits,entities)?;document_native::blocks_text_into(&mut slide.notes,notes,control,limits,entities)})}
/// 🕳️ The empty typed root every native prefix starts from.
pub fn empty()->SemioPresentationSnapshot{SemioPresentationSnapshot{schema:String::new(),masters:Vec::new(),layouts:Vec::new(),slides:Vec::new()}}
