//! 📏️ borrowed Rewriting bounds retain actual fields and pay only concrete traversal frontiers.
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::Rule;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_framework_graph_manifest::PropertyValue;
use semio_framework_value::ValueError;
use semio_os_kernel::sqlite_snapshot::{SqliteSnapshotControl,artifact::NativeEncodingBound};
type Bound<'a,'p>=NativeEncodingBound<'a,'p>;
pub fn text(value:&str,bound:&mut Bound<'_,'_>)->Result<(),ValueError>{bound.add(128)?;bound.repeated(value.len(),6)}
fn optional(value:&Option<String>,bound:&mut Bound<'_,'_>)->Result<(),ValueError>{match value{Some(value)=>text(value,bound),None=>bound.add(128)}}
pub fn property(value:&PropertyValue,bound:&mut Bound<'_,'_>)->Result<(),ValueError>{
 let mut pending=bound.allocate_frontier(1)?;bound.push_frontier(&mut pending,value)?;
 while let Some(value)=pending.pop(){bound.add(256)?;match value{
  PropertyValue::Null|PropertyValue::Bool(_)=>{},PropertyValue::Number(_)=>bound.add(1100)?,PropertyValue::String(value)|PropertyValue::Integer(value)|PropertyValue::Ref(value)=>text(value,bound)?,PropertyValue::Bytes(value)=>bound.repeated(value.len(),6)?,
  PropertyValue::Array(values)=>for value in values{bound.push_frontier(&mut pending,value)?;},
  PropertyValue::Object(values)=>for(key,value)in values.iter(){text(key,bound)?;bound.push_frontier(&mut pending,value)?;},
 }}
 Ok(())
}
fn jack(value:&JackSnapshot,bound:&mut Bound<'_,'_>)->Result<(),ValueError>{
 bound.add(2048)?;for value in[&value.schema,&value.name,&value.query,&value.content.child_id,&value.content.target.artifact_id,&value.content.target.dialect.artifact_kind,&value.content.target.dialect.standard,&value.content.target.dialect.subset]{text(value,bound)?;}
 text(&value.manifest_id,bound)?;optional(&value.root_node_id,bound)?;bound.repeated(3,1100)?;
 Ok(())
}
pub fn rule(value:&Rule,bound:&mut Bound<'_,'_>)->Result<(),ValueError>{
 bound.add(1024)?;optional(&value.condition,bound)?;
 for node in &value.nodes{bound.add(512)?;text(&node.var,bound)?;optional(&node.kind,bound)?;optional(&node.new_kind,bound)?;optional(&node.group,bound)?;for port in &node.ports{bound.add(256)?;text(&port.id,bound)?;optional(&port.kind,bound)?;optional(&port.new_kind,bound)?;}}
 for edge in &value.edges{bound.add(512)?;text(&edge.var,bound)?;optional(&edge.kind,bound)?;optional(&edge.new_kind,bound)?;optional(&edge.group,bound)?;for end in[&edge.source,&edge.target]{text(&end.node,bound)?;optional(&end.port,bound)?;}}
 for value in &value.groups{bound.add(512)?;text(&value.name,bound)?;optional(&value.condition,bound)?;}
 for value in &value.assignments{bound.add(512)?;text(&value.var,bound)?;text(&value.property,bound)?;text(&value.expression,bound)?;}
 for value in &value.parameters{bound.add(512)?;text(&value.name,bound)?;property(&value.default,bound)?;}
 Ok(())
}
pub(super) fn preflight(value:&RewritingSnapshot,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{
 let mut bound=NativeEncodingBound::new(control)?;bound.add(2048)?;jack(&value.working_graph,&mut bound)?;rule(&value.rule,&mut bound)?;
 for(key,value)in value.parameter_bindings.iter(){text(key,&mut bound)?;property(value,&mut bound)?;}
 for(key,_)in value.rule_layout.iter(){text(key,&mut bound)?;bound.repeated(2,1100)?;}
 bound.finish()
}
