//! ⚖️ The laws every embedded catalog obeys, included by the reader's own tests and by each standard's: equal to the neutral JSON under third-party `serde_json`, and to IfcOpenShell's knowledge of the schema.
use super::{IfcAttributeDeclaration,IfcCatalog,IfcTypeExpression};
use serde_json::{json,Map,Value};
fn expression(value:&IfcTypeExpression)->Value{match value.item.as_deref(){None=>json!({"kind":value.kind,"name":value.name,"width":value.width,"fixed":value.fixed}),Some(item)=>json!({"kind":value.kind,"aggregate":value.aggregate,"lower":value.lower,"upper":value.upper,"lowerExpression":value.lower_expression,"upperExpression":value.upper_expression,"unique":value.unique,"optional":value.optional,"item":expression(item)})}}
fn attribute(value:&IfcAttributeDeclaration)->Value{json!({"name":value.name,"typeExpr":expression(&value.type_expr),"optional":value.optional,"derived":value.derived,"declaredBy":value.declared_by})}
pub fn catalog_value(catalog:&IfcCatalog)->Value{
let entities:Map<String,Value>=catalog.entities.iter().map(|(key,e)|(key.clone(),json!({"name":e.name,"abstractEntity":e.abstract_entity,"supertype":e.supertype,"attributes":e.attributes.iter().map(attribute).collect::<Vec<_>>(),"allAttributes":e.all_attributes.iter().map(attribute).collect::<Vec<_>>(),"derived":e.derived.iter().map(|d|json!({"name":d.name,"typeExpr":expression(&d.type_expr),"redeclares":d.redeclares,"expression":d.expression})).collect::<Vec<_>>(),"inverse":e.inverse,"uniqueRules":e.unique_rules,"whereRules":e.where_rules,"supertypeExpression":e.supertype_expression}))).collect();
let types:Map<String,Value>=catalog.types.iter().map(|(key,t)|{let mut row=json!({"name":t.name,"kind":t.kind,"members":t.members,"whereRules":t.where_rules});if let(Some(expr),Some(map))=(&t.type_expr,row.as_object_mut()){map.insert("typeExpr".into(),expression(expr));}(key.clone(),row)}).collect();
json!({"schema":catalog.schema,"version":catalog.version,"source":{"url":catalog.source_url,"mirror":catalog.source_mirror,"sha256":catalog.source_sha256},"entities":entities,"types":types,"functions":catalog.functions,"rules":catalog.rules})
}
/// ⚖️ Assert the decoded catalog equals the retained-declaration JSON member for member, ignoring the generator-only `validation` facet.
pub fn assert_catalog_matches_json(catalog:&IfcCatalog,json_text:&str){
let mut expected:Value=serde_json::from_str(json_text).unwrap();
expected.as_object_mut().unwrap().remove("validation");
let actual=catalog_value(catalog);
for member in ["schema","version","source","functions","rules","types"]{assert_eq!(actual[member],expected[member],"{member}");}
let(actual_entities,expected_entities)=(actual["entities"].as_object().unwrap(),expected["entities"].as_object().unwrap());
assert_eq!(actual_entities.len(),expected_entities.len());
for(key,row)in expected_entities{assert_eq!(actual_entities.get(key),Some(row),"{key}");}
assert_eq!(actual,expected);
}
/// ⚖️ Assert entities, inheritance, attribute order, optionality, derived positions, enumerations and selects equal the reference IfcOpenShell wrote.
pub fn assert_catalog_matches_ifcopenshell(catalog:&IfcCatalog,reference_text:&str){
let reference:Value=serde_json::from_str(reference_text).unwrap();
assert_eq!(reference["implementation"],"IfcOpenShell");
let spelled=|attributes:&[IfcAttributeDeclaration]|attributes.iter().map(|a|if a.optional{format!("{}?",a.name)}else{a.name.clone()}).collect::<Vec<_>>();
let entities=reference["entities"].as_object().unwrap();
assert_eq!(catalog.entities.len(),entities.len());
for(key,row)in entities{
let entity=&catalog.entities[key];
assert_eq!(json!(entity.supertype.as_ref().map(|name|name.to_uppercase())),row[0],"{key} supertype");
assert_eq!(json!(entity.abstract_entity),row[1],"{key} abstract");
assert_eq!(json!(spelled(&entity.attributes)),row[2],"{key} attributes");
let mut chain=Vec::new();
let mut current=Some(key.as_str());
while let Some(name)=current{chain.splice(0..0,entities[name][2].as_array().unwrap().iter().cloned());current=entities[name][0].as_str();}
assert_eq!(json!(spelled(&entity.all_attributes)),Value::Array(chain),"{key} inherited attributes");
assert_eq!(json!(entity.all_attributes.iter().enumerate().filter(|(_,a)|a.derived).map(|(index,_)|index).collect::<Vec<_>>()),row[3],"{key} derived");
}
for(kind,member)in[("enum","enumerations"),("select","selects")]{
let expected=reference[member].as_object().unwrap();
assert_eq!(catalog.types.values().filter(|t|t.kind==kind).count(),expected.len(),"{member}");
for(key,row)in expected{
let mut members:Vec<String>=catalog.types[key].members.iter().map(|m|m.to_uppercase()).collect();
if kind=="select"{members.sort();}
assert_eq!(members,row.as_array().unwrap().iter().map(|m|m.as_str().unwrap().to_uppercase()).collect::<Vec<_>>(),"{key}");
}
}
}
