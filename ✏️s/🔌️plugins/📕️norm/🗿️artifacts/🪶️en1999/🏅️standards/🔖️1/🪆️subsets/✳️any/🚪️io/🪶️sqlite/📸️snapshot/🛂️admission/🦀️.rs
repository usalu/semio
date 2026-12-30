//! 🪶️ Borrowed aluminium sections, actions and keyed connection details before typed ownership.
use crate::sqlite::snapshot::*;
use semio_framework_dsl_record::RecordValue as R;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_s_artifact_norm_contract::sqlite_native as n;
use semio_s_artifact_norm_contract::sqlite_native::Column::*;
const PRODUCT:&[&str]=&["sheet","extrudedProfile","extrudedTube","extrudedBar","drawnTube","forging"];
const SECTION_KIND:&[&str]=&["extrudedI","channel","angle","rhs","box","chs","free"];
const PROCESS:&[&str]=&["mig","tig"];
const DIRECTION:&[&str]=&["longitudinal","transverse"];
const ACTION_KIND:&[&str]=&["permanent","imposed","snow","wind","temperature","fire"];
const CATEGORY_KIND:&[&str]=&["selfWeight","office","snow","wind"];
const SOURCE:&[&str]=&["udl","external"];
const CONNECTION_KIND:&[&str]=&["bolted","welded","combined","pinned"];
const FORCE_METHOD:&[&str]=&["elastic","instantaneousCentre"];
const FABRICATION:&[&str]=&["a","b","c"];
const RING_KIND:&[&str]=&["outer","hole"];
const DETAIL:&[&str]=&["plain","buttWeld","filletWeld","bolted","riveted","other"];
const POSITION:&[&str]=&["end","interior"];
const SIDES:&[&str]=&["one","two"];
fn count(root:&R)->Result<usize,ValueError>{let mut rows=1;for id in (1..=15).chain(17..=18){rows=n::add(rows,n::list(n::field(root,id)?)?.len())?}for(id,nested)in[(2,7),(3,14),(4,4),(7,6),(8,7)]{for item in n::list(n::field(root,id)?)?{rows=n::add(rows,n::list(n::field(n::record(item)?,nested)?)?.len())?;if id==4{rows=n::add(rows,2)?}}}Ok(rows)}
fn actions(out:&mut RowWriter<'_,'_>,table:&str,parent:i64,r:&R,id:u16)->Result<(),ValueError>{for(index,a)in n::list(n::field(r,id)?)?.iter().enumerate(){n::entity(out,table,parent,index,&n::cells(n::record(a)?,[Text(0),Enumeration(1,ACTION_KIND),Enumeration(2,CATEGORY_KIND),Enumeration(3,SOURCE),Real(4),Real(5),Real(6),Real(7),Real(8),Real(9),Real(10),Real(11),Real(12)])?,ACTION)?;}Ok(())}
fn write(root:&R,out:&mut RowWriter<'_,'_>)->Result<(),ValueError>{
 out.insert_key("en1999_document",1,&n::cells(root,[Enumeration(0,&["En","De"]),Enumeration(16,&["RC1","RC2","RC3"])])?)?;
 for(index,m)in n::list(n::field(root,1)?)?.iter().enumerate(){let c=n::cells(n::record(m)?,[Text(0),Text(1),Enumeration(2,PRODUCT)])?;out.insert("en1999_material",&[Cell::Integer(1),n::ordinal(index)?,c[0],c[1],c[2]])?;}
 for(index,s)in n::list(n::field(root,2)?)?.iter().enumerate(){let s=n::record(s)?;let parent=n::entity(out,"en1999_section",1,index,&n::cells(s,[Text(0),Enumeration(1,SECTION_KIND),Real(2),Real(3),Real(4),Real(5),Real(6)])?,SECTION)?;
 for(index,p)in n::list(n::field(s,7)?)?.iter().enumerate(){n::entity(out,"en1999_plate_element",parent,index,&n::cells(n::record(p)?,[Text(0),Real(1),Real(2),Boolean(3),Boolean(4),Real(5),Enumeration(6,PROCESS),Boolean(7),Enumeration(8,DIRECTION),Real(9),Real(10)])?,PLATE)?;}}
 for(index,m)in n::list(n::field(root,3)?)?.iter().enumerate(){let m=n::record(m)?;let parent=n::entity(out,"en1999_member",1,index,&n::cells(m,[Text(0),Text(1),Text(2),Real(3),Enumeration(4,&["simplySupported","continuous","cantilever"]),Real(5),Real(6),Real(7),Real(8),Real(9),Boolean(10),Real(11),Boolean(12),Real(13)])?,MEMBER)?;actions(out,"en1999_member_action",parent,m,14)?;}
 for(index,c)in n::list(n::field(root,4)?)?.iter().enumerate(){let c=n::record(c)?;let cells=n::cells(c,[Text(0),Text(1),Text(2),Enumeration(3,CONNECTION_KIND),Real(7),Real(8),Enumeration(9,FORCE_METHOD)])?;let parent=out.insert_float("en1999_connection",&[Cell::Integer(1),n::ordinal(index)?,cells[0],cells[1],cells[2],cells[3],cells[4],cells[5],cells[6]],CONNECTION)?;actions(out,"en1999_connection_action",parent,c,4)?;
 out.insert_key_float("en1999_bolt_group",parent,&n::cells(n::record(n::field(c,5)?)?,[Text(0),Real(1),Unsigned(2,u32::MAX as u64),Unsigned(3,u32::MAX as u64),Real(4),Real(5),Real(6),Real(7)])?,BOLTS)?;
 out.insert_key_float("en1999_weld_group",parent,&n::cells(n::record(n::field(c,6)?)?,[Text(0),Real(1),Real(2),Real(3),Enumeration(4,DIRECTION),Real(5)])?,WELDS)?;}
 for(index,f)in n::list(n::field(root,5)?)?.iter().enumerate(){n::entity(out,"en1999_fire_scenario",1,index,&n::cells(n::record(f)?,[Text(0),Text(1),Real(2),Real(3)])?,FIRE)?;}
 for(index,f)in n::list(n::field(root,6)?)?.iter().enumerate(){n::entity(out,"en1999_fatigue_detail",1,index,&n::cells(n::record(f)?,[Text(0),Text(1),Text(2),Real(3),Real(4),Real(5),Real(6),Real(7)])?,FATIGUE)?;}
 for(index,s)in n::list(n::field(root,7)?)?.iter().enumerate(){let s=n::record(s)?;let parent=n::entity(out,"en1999_cold_formed_sheet",1,index,&n::cells(s,[Text(0),Text(1),Real(2),Real(3),Real(4),Boolean(5)])?,SHEET)?;actions(out,"en1999_sheet_action",parent,s,6)?;}
 for(index,s)in n::list(n::field(root,8)?)?.iter().enumerate(){let s=n::record(s)?;let parent=n::entity(out,"en1999_shell",1,index,&n::cells(s,[Text(0),Text(1),Real(2),Real(3),Real(4),Boolean(5),Enumeration(6,FABRICATION)])?,SHELL)?;actions(out,"en1999_shell_action",parent,s,7)?;}
 for(index,p)in n::list(n::field(root,9)?)?.iter().enumerate(){n::entity(out,"en1999_placement",1,index,&n::cells(n::record(p)?,[Text(0),Real(1),Real(2),Real(3),Real(4)])?,PLACEMENT)?;}
 for(index,w)in n::list(n::field(root,10)?)?.iter().enumerate(){n::entity(out,"en1999_weld_run",1,index,&n::cells(n::record(w)?,[Text(0),Text(1),Text(2),Real(3),Real(4),Real(5),Real(6),Enumeration(7,PROCESS),Boolean(8),Enumeration(9,DIRECTION),Real(10)])?,WELD_RUN)?;}
 for(index,v)in n::list(n::field(root,11)?)?.iter().enumerate(){n::entity(out,"en1999_section_vertex",1,index,&n::cells(n::record(v)?,[Text(0),Text(1),Enumeration(2,RING_KIND),Text(3),Real(4),Real(5)])?,VERTEX)?;}
 for(index,x)in n::list(n::field(root,12)?)?.iter().enumerate(){n::entity(out,"en1999_fatigue_category",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Text(2),Text(3),Enumeration(4,DETAIL),Real(5),Real(6),Real(7)])?,CATEGORY)?;}
 for(index,x)in n::list(n::field(root,13)?)?.iter().enumerate(){n::entity(out,"en1999_patch_load",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Enumeration(2,POSITION),Real(3),Real(4),Real(5),Real(6),Real(7),Real(8)])?,PATCH)?;}
 for(index,x)in n::list(n::field(root,14)?)?.iter().enumerate(){n::entity(out,"en1999_ring_stiffener",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Real(2),Real(3),Real(4),Boolean(5)])?,RING)?;}
 for(index,x)in n::list(n::field(root,15)?)?.iter().enumerate(){n::entity(out,"en1999_transverse_stiffener",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Real(2),Real(3),Real(4),Enumeration(5,SIDES)])?,STIFFENER)?;}
for(index,x)in n::list(n::field(root,17)?)?.iter().enumerate(){n::entity(out,"en1999_sheet_profile",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Real(2),Real(3),Real(4),Real(5)])?,SHEET_PROFILE)?;}
for(index,x)in n::list(n::field(root,18)?)?.iter().enumerate(){n::entity(out,"en1999_fire_insulation",1,index,&n::cells(n::record(x)?,[Text(0),Text(1),Real(2),Real(3),Real(4),Real(5)])?,FIRE_INSULATION)?;}
 Ok(())
}
/// 🛂️ Twenty-five authored tables and complete copied semantic controls.
pub fn admit(root:&R,native:&mut NativeDecodeControl<'_>,limits:store::sqlite_snapshot::SqliteDatabaseLimits)->Result<(),ValueError>{n::admit(root,native,limits,En1999Snapshot::SQLITE_SCHEMA,25,34,count(root)?,write)}
