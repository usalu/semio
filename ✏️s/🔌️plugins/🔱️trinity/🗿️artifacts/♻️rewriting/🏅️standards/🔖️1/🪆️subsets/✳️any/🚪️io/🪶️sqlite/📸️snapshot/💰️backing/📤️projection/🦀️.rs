//! ♻️ full eighteen-table owner projection with paid borrowed frontiers.
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, Rule, RuleDangling, RuleMode, RulePortDirection, RulePortRole, RuleRole};
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;

use semio_framework_graph_manifest::PropertyValue;
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_os_kernel::sqlite_snapshot::{SqliteDatabase,SqliteSnapshotControl,SqliteSnapshotPhase,transfer,artifact::{Projection,Cell,FloatColumn,insert_ieee754}};
const SQL:&str=include_str!("../../🗄️.sql");
fn limit(message:&str)->ValueError{ValueError::new(ValueRefusalKind::WorkLimit,message)}
fn invariant(message:&str)->ValueError{ValueError::new(ValueRefusalKind::InvariantViolated,message)}
fn ordinal(value:usize)->Result<i64,ValueError>{i64::try_from(value).map_err(|_|limit("Rewriting ordinal exceeds signed SQLite range"))}
fn optional(value:&Option<String>)->Cell<'_>{value.as_deref().map(Cell::Text).unwrap_or(Cell::Null)}
fn add(total:&mut usize,count:usize,c:&SqliteSnapshotControl<'_>)->Result<(),ValueError>{*total=total.checked_add(count).ok_or_else(||limit("Rewriting row count overflow"))?;c.check_rows(*total)}
fn push<'a>(values:&mut Vec<&'a PropertyValue>,value:&'a PropertyValue,c:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{
 if values.len()==values.capacity(){let count=values.capacity().checked_mul(2).and_then(|n|n.checked_add(1)).ok_or_else(||limit("Rewriting frontier count overflow"))?;let mut next=transfer::reserve(count,c)?;next.append(values);*values=next;}
 values.push(value);Ok(())
}
fn property_rows(value:&PropertyValue,total:&mut usize,c:&mut SqliteSnapshotControl<'_>,phase:SqliteSnapshotPhase)->Result<(),ValueError>{
 let mut stack=transfer::reserve(1,c)?;stack.push(value);
 while let Some(value)=stack.pop(){
  add(total,match value{PropertyValue::Null=>1,PropertyValue::Bool(_)|PropertyValue::Number(_)|PropertyValue::String(_)|PropertyValue::Integer(_)|PropertyValue::Bytes(_)|PropertyValue::Ref(_)=>2,PropertyValue::Array(values)=>values.len().checked_add(1).ok_or_else(||limit("Rewriting array count overflow"))?,PropertyValue::Object(values)=>values.len().checked_add(1).ok_or_else(||limit("Rewriting object count overflow"))?},c)?;
  match value{PropertyValue::Array(values)=>for value in values{push(&mut stack,value,c)?;},PropertyValue::Object(values)=>for value in values.values(){push(&mut stack,value,c)?;},_=>{}}
  c.checkpoint(phase,*total,0)?;
 }
 Ok(())
}
pub(super) fn forecast(value:&RewritingSnapshot,c:&mut SqliteSnapshotControl<'_>,phase:SqliteSnapshotPhase)->Result<usize,ValueError>{
 c.checkpoint(phase,0,0)?;let mut total=5; c.check_rows(total)?;
 add(&mut total,value.rule_layout.len(),c)?;add(&mut total,value.parameter_bindings.len(),c)?;
 for property in value.parameter_bindings.values(){property_rows(property,&mut total,c,phase)?;}
 add(&mut total,value.rule.nodes.len(),c)?;for node in &value.rule.nodes{add(&mut total,node.ports.len(),c)?;}
 add(&mut total,value.rule.edges.len(),c)?;add(&mut total,value.rule.groups.len(),c)?;add(&mut total,value.rule.assignments.len(),c)?;add(&mut total,value.rule.parameters.len(),c)?;
 for value in &value.rule.parameters{property_rows(&value.default,&mut total,c,phase)?;}
 c.checkpoint(phase,total,total)?;Ok(total)
}
enum Edge<'a>{Array(i64,usize),Object(i64,usize,&'a str)}
fn property(value:&PropertyValue,out:&mut Projection<'_,'_>,total:usize)->Result<i64,ValueError>{
 let mut stack=out.allocate_frontier(1)?;stack.push((None,value));let mut root=None;
 while let Some((edge,value))=stack.pop(){
  let variant=match value{PropertyValue::Null=>"null",PropertyValue::Bool(_)=>"bool",PropertyValue::Number(_)=>"number",PropertyValue::String(_)=>"string",PropertyValue::Integer(_)=>"integer",PropertyValue::Bytes(_)=>"bytes",PropertyValue::Ref(_)=>"ref",PropertyValue::Array(_)=>"array",PropertyValue::Object(_)=>"object"};
  let id=out.insert("rewriting_value",&[Cell::Text(variant)])?;
  match edge{None=>root=Some(id),Some(Edge::Array(parent,n))=>{out.insert("rewriting_array_element",&[Cell::Integer(parent),Cell::Integer(ordinal(n)?),Cell::Integer(id)])?;},Some(Edge::Object(parent,n,key))=>{out.insert("rewriting_object_member",&[Cell::Integer(parent),Cell::Integer(ordinal(n)?),Cell::Text(key),Cell::Integer(id)])?;}}
  match value{
   PropertyValue::Null=>{},PropertyValue::Bool(value)=>{out.insert("rewriting_boolean",&[Cell::Integer(id),Cell::Integer(i64::from(*value))])?;},
   PropertyValue::Number(value)=>{insert_ieee754(out,"rewriting_number",&[Cell::Integer(id),Cell::Real(*value)],&[FloatColumn::Binary64(2)])?;},
   PropertyValue::Integer(value)=>{super::integer(value,out.control,SqliteSnapshotPhase::ProjectSnapshot)?;out.insert("rewriting_scalar",&[Cell::Integer(id),Cell::Text(value)])?;},
   PropertyValue::String(value)|PropertyValue::Ref(value)=>{out.insert("rewriting_scalar",&[Cell::Integer(id),Cell::Text(value)])?;},
   PropertyValue::Bytes(value)=>{out.insert("rewriting_scalar",&[Cell::Integer(id),Cell::Blob(value)])?;},
   PropertyValue::Array(values)=>for(n,value)in values.iter().enumerate().rev(){out.push_frontier(&mut stack,(Some(Edge::Array(id,n)),value))?;},
   PropertyValue::Object(values)=>for(n,(key,value))in values.iter().enumerate().rev(){out.push_frontier(&mut stack,(Some(Edge::Object(id,n,key)),value))?;},
  }
  out.checkpoint_total(total)?;
 }
 root.ok_or_else(||invariant("Rewriting property walk lost its root"))
}
fn role(value:RuleRole)->&'static str{match value{RuleRole::Preserve=>"preserve",RuleRole::Delete=>"delete",RuleRole::Create=>"create",RuleRole::Forbid=>"forbid"}}
fn flag(value:bool)->Cell<'static>{Cell::Integer(i64::from(value))}
fn optional_flag(value:Option<bool>)->Cell<'static>{value.map(flag).unwrap_or(Cell::Null)}
fn rule(value:&Rule,document:i64,out:&mut Projection<'_,'_>,total:usize)->Result<(),ValueError>{
 let strategy=&value.strategy;
 let mode=match strategy.mode{RuleMode::Once=>"once",RuleMode::All=>"all",RuleMode::Exhaustive=>"exhaustive"};
 let dangling=match strategy.dangling{RuleDangling::Delete=>"delete",RuleDangling::Refuse=>"refuse"};
 let id=out.insert("rewriting_rule",&[Cell::Integer(document),optional(&value.condition),Cell::Text(mode),Cell::Text(dangling),flag(strategy.injective),Cell::Integer(i64::from(strategy.limits.steps)),Cell::Integer(i64::from(strategy.limits.elements)),Cell::Integer(i64::from(strategy.limits.matches)),strategy.times.map(|times|Cell::Integer(i64::from(times))).unwrap_or(Cell::Null)])?;
 for(n,node)in value.nodes.iter().enumerate(){
  let row=out.insert("rewriting_node",&[Cell::Integer(id),Cell::Integer(ordinal(n)?),Cell::Text(&node.var),optional(&node.kind),Cell::Text(role(node.role)),optional(&node.group),flag(node.ensure),optional(&node.new_kind)])?;
  for(n,port)in node.ports.iter().enumerate(){let direction=port.direction.map(|direction|match direction{RulePortDirection::In=>"in",RulePortDirection::Out=>"out",RulePortDirection::Undirected=>"undirected"});out.insert("rewriting_port",&[Cell::Integer(row),Cell::Integer(ordinal(n)?),Cell::Text(&port.id),optional(&port.kind),direction.map(Cell::Text).unwrap_or(Cell::Null),optional(&port.new_kind),port.role.map(|role|Cell::Text(match role{RulePortRole::Delete=>"delete",RulePortRole::Create=>"create"})).unwrap_or(Cell::Null),optional_flag(port.any),optional_flag(port.free)])?;}
  out.checkpoint_total(total)?;
 }
 for(n,edge)in value.edges.iter().enumerate(){out.insert("rewriting_edge",&[Cell::Integer(id),Cell::Integer(ordinal(n)?),Cell::Text(&edge.var),optional(&edge.kind),Cell::Text(role(edge.role)),optional(&edge.group),flag(edge.ensure),flag(edge.directed),Cell::Text(&edge.source.node),optional(&edge.source.port),Cell::Text(&edge.target.node),optional(&edge.target.port),optional(&edge.new_kind)])?;out.checkpoint_total(total)?;}
 for(n,value)in value.assignments.iter().enumerate(){out.insert("rewriting_assignment",&[Cell::Integer(id),Cell::Integer(ordinal(n)?),Cell::Text(&value.var),Cell::Text(&value.property),Cell::Text(&value.expression)])?;out.checkpoint_total(total)?;}
 for(n,value)in value.parameters.iter().enumerate(){let root=property(&value.default,out,total)?;out.insert("rewriting_parameter",&[Cell::Integer(id),Cell::Integer(ordinal(n)?),Cell::Text(&value.name),Cell::Text(match value.kind{ParameterKind::String=>"string",ParameterKind::Number=>"number",ParameterKind::Boolean=>"boolean"}),Cell::Integer(root)])?;out.checkpoint_total(total)?;}
 for(n,value)in value.groups.iter().enumerate(){out.insert("rewriting_group",&[Cell::Integer(id),Cell::Integer(ordinal(n)?),Cell::Text(&value.name),optional(&value.condition)])?;out.checkpoint_total(total)?;}
 Ok(())
}
fn jack(value:&JackSnapshot,out:&mut Projection<'_,'_>,total:usize)->Result<i64,ValueError>{
 let id=out.insert("jack_document",&[Cell::Text(&value.schema),Cell::Text(&value.name),Cell::Text(&value.manifest_id),optional(&value.root_node_id),Cell::Text(&value.query)])?;
 insert_ieee754(out,"jack_camera",&[Cell::Integer(id),Cell::Real(value.camera.x),Cell::Real(value.camera.y),Cell::Real(value.camera.zoom)],&[FloatColumn::Binary64(2),FloatColumn::Binary64(3),FloatColumn::Binary64(4)])?;
 let child=&value.content;let target=&child.target;
 out.insert("jack_content_child",&[Cell::Integer(id),Cell::Text(&child.child_id),Cell::Text(&target.artifact_id),Cell::Text(&target.dialect.artifact_kind),Cell::Text(&target.dialect.standard),Cell::Text(&target.dialect.subset)])?;
 out.checkpoint_total(total)?;Ok(id)
}
pub(in super::super) fn project(value:&RewritingSnapshot,c:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{
 let total=forecast(value,c,SqliteSnapshotPhase::ProjectSnapshot)?;let mut out=Projection::new(SQL,c)?;
 let working=jack(&value.working_graph,&mut out,total)?;let document=out.insert("rewriting_document",&[Cell::Integer(working)])?;
 for(key,LayoutPoint{x,y})in value.rule_layout.iter(){insert_ieee754(&mut out,"rewriting_layout",&[Cell::Integer(document),Cell::Text(key),Cell::Real(*x),Cell::Real(*y)],&[FloatColumn::Binary64(3),FloatColumn::Binary64(4)])?;}
 for(key,value)in value.parameter_bindings.iter(){let root=property(value,&mut out,total)?;out.insert("rewriting_binding",&[Cell::Integer(document),Cell::Text(key),Cell::Integer(root)])?;}
 rule(&value.rule,document,&mut out,total)?;
 out.checkpoint_total(total)?;out.finish()
}
