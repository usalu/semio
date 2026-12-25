//! 🪆️ full typed parent reconstruction; the composed Semio child remains a literal handle.
use super::{indexes::{Rows,invalid},properties::{Reader,retire}};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, ParameterSpec, Rule, RuleAssignment, RuleDangling, RuleEdge, RuleEndpoint, RuleGroup, RuleLimits, RuleMode, RuleNode, RulePort, RulePortDirection, RulePortRole, RuleRole, RuleStrategy};
use crate::standards::v1::subsets::any::schema::layout::RuleLayout;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::JackContentChild;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera;
use semio_framework_graph_manifest::PropertyBag;
use semio_framework_value::{ValueError,DecodedValue};
use semio_os_kernel::sqlite_snapshot::{SqliteDatabase,SqliteRow,SqliteValue,SqliteSnapshotControl,SqliteSnapshotPhase,transfer,artifact::{FloatColumn,read_binary64}};
fn flag(row:&SqliteRow,column:usize)->Result<bool,ValueError>{match row.integer(column)?{0=>Ok(false),1=>Ok(true),_=>Err(invalid("Rewriting flag requires zero or one"))}}
fn optional_flag(row:&SqliteRow,column:usize)->Result<Option<bool>,ValueError>{match row.values[column]{SqliteValue::Null=>Ok(None),_=>flag(row,column).map(Some)}}
fn role(text:&str)->Result<RuleRole,ValueError>{match text{"preserve"=>Ok(RuleRole::Preserve),"delete"=>Ok(RuleRole::Delete),"create"=>Ok(RuleRole::Create),"forbid"=>Ok(RuleRole::Forbid),_=>Err(invalid("Rewriting role is undeclared"))}}
fn limit(row:&SqliteRow,column:usize)->Result<u32,ValueError>{u32::try_from(row.integer(column)?).map_err(|_|invalid("Rewriting limit exceeds its unsigned range"))}
fn rule(document_id:i64,read:&mut Reader<'_,'_,'_>)->Result<Rule,ValueError>{
 let row=read.rows.body(9,document_id,read.control)?;let id=row.rowid;
 let mut rule=DecodedValue::new(Rule::default(),retire);
 rule.get_mut().condition=read.optional(row,2)?;
 let mode=match row.text(3)?{"once"=>RuleMode::Once,"all"=>RuleMode::All,"exhaustive"=>RuleMode::Exhaustive,_=>return Err(invalid("Rewriting mode is undeclared"))};
 let dangling=match row.text(4)?{"delete"=>RuleDangling::Delete,"refuse"=>RuleDangling::Refuse,_=>return Err(invalid("Rewriting dangling policy is undeclared"))};
 rule.get_mut().strategy=RuleStrategy{mode,dangling,injective:flag(row,5)?,limits:RuleLimits{steps:limit(row,6)?,elements:limit(row,7)?,matches:limit(row,8)?},times:match row.values[9]{SqliteValue::Null=>None,_=>Some(limit(row,9)?)}};
 for _ in 0..4{read.scalar()?;}
 let rows=read.rows.children(10,id,true,read.control)?;rule.get_mut().nodes=transfer::reserve(rows.len(),read.control)?;
 for row in rows{
  let var=read.text(row,3)?;let kind=read.optional(row,4)?;let role=role(row.text(5)?)?;let group=read.optional(row,6)?;let ensure=flag(row,7)?;let new_kind=read.optional(row,8)?;
  let ports=read.rows.children(11,row.rowid,true,read.control)?;let mut values=transfer::reserve(ports.len(),read.control)?;
  for port in ports{let id=read.text(port,3)?;let kind=read.optional(port,4)?;let direction=match port.optional_text(5)?{None=>None,Some("in")=>Some(RulePortDirection::In),Some("out")=>Some(RulePortDirection::Out),Some("undirected")=>Some(RulePortDirection::Undirected),Some(_)=>return Err(invalid("Rewriting port direction is undeclared"))};let new_kind=read.optional(port,6)?;let role=match port.optional_text(7)?{None=>None,Some("delete")=>Some(RulePortRole::Delete),Some("create")=>Some(RulePortRole::Create),Some(_)=>return Err(invalid("Rewriting port role is undeclared"))};let any=optional_flag(port,8)?;let free=optional_flag(port,9)?;values.push(RulePort{id,kind,direction,new_kind,role,any,free});}
  rule.get_mut().nodes.push(RuleNode{var,kind,new_kind,role,group,ensure,ports:values});
 }
 let rows=read.rows.children(12,id,true,read.control)?;rule.get_mut().edges=transfer::reserve(rows.len(),read.control)?;
 for row in rows{let var=read.text(row,3)?;let kind=read.optional(row,4)?;let role=role(row.text(5)?)?;let group=read.optional(row,6)?;let ensure=flag(row,7)?;let directed=flag(row,8)?;
  let source=RuleEndpoint{node:read.text(row,9)?,port:read.optional(row,10)?};let target=RuleEndpoint{node:read.text(row,11)?,port:read.optional(row,12)?};let new_kind=read.optional(row,13)?;
  rule.get_mut().edges.push(RuleEdge{var,kind,new_kind,role,group,ensure,directed,source,target});}
 let rows=read.rows.children(13,id,true,read.control)?;rule.get_mut().assignments=transfer::reserve(rows.len(),read.control)?;
 for row in rows{let var=read.text(row,3)?;let property=read.text(row,4)?;let expression=read.text(row,5)?;rule.get_mut().assignments.push(RuleAssignment{var,property,expression});}
 let rows=read.rows.children(14,id,true,read.control)?;rule.get_mut().parameters=transfer::reserve(rows.len(),read.control)?;
 for row in rows{let name=read.text(row,3)?;let kind=match row.text(4)?{"string"=>ParameterKind::String,"number"=>ParameterKind::Number,"boolean"=>ParameterKind::Boolean,_=>return Err(invalid("Rewriting parameter kind is undeclared"))};let default=DecodedValue::new(read.property(row.integer(5)?)?,retire);rule.get_mut().parameters.push(ParameterSpec{name,kind,default:default.take()});}
 let rows=read.rows.children(15,id,true,read.control)?;rule.get_mut().groups=transfer::reserve(rows.len(),read.control)?;
 for row in rows{let name=read.text(row,3)?;let condition=read.optional(row,4)?;rule.get_mut().groups.push(RuleGroup{name,condition});}
 Ok(rule.take())
}
fn jack(id:i64,read:&mut Reader<'_,'_,'_>)->Result<JackSnapshot,ValueError>{
 let row=read.rows.take(16,id,read.control)?;
 let schema=read.text(row,1)?;let name=read.text(row,2)?;let manifest_id=read.text(row,3)?;let root_node_id=read.optional(row,4)?;let query=read.text(row,5)?;
 if schema!=JackSnapshot::SCHEMA{return Err(invalid("Jack document schema identity"))}
 let camera=read.rows.body(17,id,read.control)?;
 let floats=&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4)];
 let camera=Camera{x:read_binary64(camera,2,floats)?,y:read_binary64(camera,3,floats)?,zoom:read_binary64(camera,4,floats)?};read.scalar()?;read.scalar()?;read.scalar()?;
 let child=read.rows.body(18,id,read.control)?;
 let child_id=read.text(child,2)?;let artifact_id=read.text(child,3)?;let artifact_kind=read.text(child,4)?;let standard=read.text(child,5)?;let subset=read.text(child,6)?;
 if artifact_kind!="s.stdio.semio"||standard!="v1"||subset!="graph"{return Err(invalid("Jack child requires its exact Semio graph dialect"))}
 let content=JackContentChild::new(child_id,semio_framework_artifact_reference::ArtifactRef{artifact_id,dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind,standard,subset}});
 Ok(JackSnapshot{schema,name,manifest_id,camera,content,root_node_id,query})
}
pub(in super::super) fn reconstruct(database:&SqliteDatabase,c:&mut SqliteSnapshotControl<'_>)->Result<RewritingSnapshot,ValueError>{
 let rows=Rows::new(database,c)?;let mut read=Reader::new(rows,c);
 let document=read.rows.root(0,read.control)?;let document_id=document.rowid;
 let graph=DecodedValue::new(jack(document.integer(1)?,&mut read)?,retire);
 let rule=DecodedValue::new(rule(document_id,&mut read)?,retire);
 let rows=read.rows.children(3,document_id,false,read.control)?;
 let mut bindings=DecodedValue::new(transfer::reserve(rows.len(),read.control)?,retire);
 for row in rows{let key=read.text(row,2)?;let value=DecodedValue::new(read.property(row.integer(3)?)?,retire);bindings.get_mut().push((key,value.take()));}
 transfer::heap_sort(bindings.get_mut(),SqliteSnapshotPhase::ReconstructSnapshot,read.control,|a,b,c|transfer::compare_text(&a.0,&b.0,SqliteSnapshotPhase::ReconstructSnapshot,c))?;
 if bindings.get().windows(2).any(|pair|pair[0].0==pair[1].0){return Err(invalid("Rewriting parameter binding keys must be unique"))}
 let rows=read.rows.children(1,document_id,false,read.control)?;
 let mut layout=transfer::reserve(rows.len(),read.control)?;
 for row in rows{let key=read.text(row,2)?;let columns=&[FloatColumn::Binary64(3),FloatColumn::Binary64(4)];let point=LayoutPoint{x:read_binary64(row,3,columns)?,y:read_binary64(row,4,columns)?};read.scalar()?;read.scalar()?;layout.push((key,point));}
 transfer::heap_sort(&mut layout,SqliteSnapshotPhase::ReconstructSnapshot,read.control,|a,b,c|transfer::compare_text(&a.0,&b.0,SqliteSnapshotPhase::ReconstructSnapshot,c))?;
 if layout.windows(2).any(|pair|pair[0].0==pair[1].0){return Err(invalid("Rewriting layout keys must be unique"))}
 let value=DecodedValue::new(RewritingSnapshot{working_graph:graph.take(),rule:rule.take(),parameter_bindings:PropertyBag::from_admitted(bindings.take()),rule_layout:RuleLayout::from_admitted(layout)},retire);
 read.rows.finish(read.control)?;Ok(value.take())
}
