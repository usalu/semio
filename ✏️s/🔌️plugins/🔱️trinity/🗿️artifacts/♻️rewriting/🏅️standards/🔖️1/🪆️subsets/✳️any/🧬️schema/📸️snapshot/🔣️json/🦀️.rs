//! 🔣️ Rewriting declared JSON maps only real owner scalar roles into closed word and property variants.
use semio_framework_graph_manifest::{compare_integer_lexemes, PropertyValue};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework_value::ValueError;
use semio_framework_value::ValueRefusalKind;
fn invalid(message:&str)->ValueError{ValueError::new(ValueRefusalKind::InvalidValue,message)}
fn fields(value:&mut DslValue)->Result<&mut Vec<(String,DslValue)>,ValueError>{match value{DslValue::Object(fields)=>Ok(fields),_=>Err(invalid("Rewriting JSON object required"))}}
fn take(value:&mut DslValue,key:&str)->Result<DslValue,ValueError>{fields(value)?.iter_mut().find(|(name,_)|name==key).map(|(_,value)|std::mem::replace(value,DslValue::Null)).ok_or_else(||invalid("Rewriting JSON declared field missing"))}
fn word(value:DslValue,decode:bool)->Result<DslValue,ValueError>{if decode{let DslValue::Object(entries)=value else{return Err(invalid("Rewriting JSON binary64 word required"))};if entries.len()!=1||entries[0].0!="bits"{return Err(invalid("Rewriting JSON binary64 fields"))}let bits=entries[0].1.as_str().ok_or_else(||invalid("Rewriting JSON word text required"))?;if bits.len()!=16||!bits.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte)){return Err(invalid("Rewriting JSON lowercase hex64 required"))}Ok(DslValue::float(f64::from_bits(u64::from_str_radix(bits,16).map_err(|_|invalid("Rewriting JSON hex64 invalid"))?)))}else{let bits=value.as_f64().ok_or_else(||invalid("Rewriting owned binary64 required"))?.to_bits();Ok(DslValue::object([("bits".into(),DslValue::String(format!("{bits:016x}")))]))}}
fn text(value: DslValue) -> Result<String, ValueError> {
    match value {
        DslValue::String(text) => Ok(text),
        _ => Err(invalid("Rewriting property text required")),
    }
}

fn bytes(value: DslValue) -> Result<Vec<u8>, ValueError> {
    let DslValue::Array(items) = value else { return Err(invalid("Rewriting property bytes required")); };
    items.iter().map(|value| {
        value.as_u64().and_then(|byte| u8::try_from(byte).ok()).ok_or_else(|| invalid("Rewriting property octet required"))
    }).collect()
}

fn typed_property(kind: &str, key: &str, value: DslValue) -> DslValue {
    DslValue::object([("kind".into(), DslValue::String(kind.into())), (key.into(), value)])
}

fn property(mut value: DslValue, decode: bool) -> Result<DslValue, ValueError> {
    if decode {
        let kind = take(&mut value, "kind")?;
        let kind = kind.as_str().ok_or_else(|| invalid("Rewriting property kind text required"))?;
        let expected = if kind == "null" { 1 } else { 2 };
        if fields(&mut value)?.len() != expected { return Err(invalid("Rewriting property closed fields required")); }
        return match kind {
            "null" => Ok(DslValue::Null),
            "bool" => {
                let value = take(&mut value, "value")?;
                if !matches!(value, DslValue::Bool(_)) { return Err(invalid("Rewriting property bool required")); }
                Ok(value)
            }
            "number" => word(take(&mut value, "value")?, true),
            "string" => Ok(PropertyValue::String(text(take(&mut value, "value")?)?).to_value()),
            "integer" => {
                let lexeme = text(take(&mut value, "value")?)?;
                if compare_integer_lexemes(&lexeme, &lexeme).is_none() {
                    return Err(invalid("Rewriting property integer lexeme required"));
                }
                Ok(PropertyValue::Integer(lexeme).to_value())
            }
            "ref" => Ok(PropertyValue::Ref(text(take(&mut value, "value")?)?).to_value()),
            "bytes" => Ok(PropertyValue::Bytes(bytes(take(&mut value, "value")?)?).to_value()),
            "array" => {
                let DslValue::Array(values) = take(&mut value, "values")? else { return Err(invalid("Rewriting property array required")); };
                Ok(DslValue::Array(values.into_iter().map(|value| property(value, true)).collect::<Result<_, _>>()?))
            }
            "object" => {
                let DslValue::Object(values) = take(&mut value, "values")? else { return Err(invalid("Rewriting property members required")); };
                Ok(DslValue::Object(values.into_iter().map(|(key, value)| property(value, true).map(|value| (key, value))).collect::<Result<_, _>>()?))
            }
            _ => Err(invalid("Rewriting property kind unknown")),
        };
    }

    let (kind, key, value) = match value {
        DslValue::Null => return Ok(DslValue::object([("kind".into(), DslValue::String("null".into()))])),
        DslValue::Bool(value) => ("bool", "value", DslValue::Bool(value)),
        DslValue::Number(value) => ("number", "value", word(DslValue::Number(value), false)?),
        value @ (DslValue::String(_) | DslValue::Bytes(_)) => match PropertyValue::from_value(value)? {
            PropertyValue::String(text) => ("string", "value", DslValue::String(text)),
            PropertyValue::Integer(lexeme) => ("integer", "value", DslValue::String(lexeme)),
            PropertyValue::Ref(id) => ("ref", "value", DslValue::String(id)),
            PropertyValue::Bytes(bytes) => ("bytes", "value", DslValue::Array(bytes.into_iter().map(|byte| DslValue::uint(u64::from(byte))).collect())),
            _ => return Err(invalid("Rewriting property scalar carrier required")),
        },
        DslValue::Array(values) => ("array", "values", DslValue::Array(values.into_iter().map(|value| property(value, false)).collect::<Result<_, _>>()?)),
        DslValue::Object(values) => ("object", "values", DslValue::Object(values.into_iter().map(|(key, value)| property(value, false).map(|value| (key, value))).collect::<Result<_, _>>()?)),
    };
    Ok(typed_property(kind, key, value))
}
fn member_property(value:&mut DslValue,key:&str,decode:bool)->Result<(),ValueError>{let member=fields(value)?.iter_mut().find(|(name,_)|name==key).ok_or_else(||invalid("Rewriting property role missing"))?;member.1=property(std::mem::replace(&mut member.1,DslValue::Null),decode)?;Ok(())}
pub fn rule(mut value:DslValue,decode:bool)->Result<DslValue,ValueError>{let DslValue::Array(items)=member(&mut value,"parameters")? else{return Err(invalid("Rewriting parameter list required"))};for item in items{member_property(item,"default",decode)?;}Ok(value)}
fn member<'a>(value:&'a mut DslValue,key:&str)->Result<&'a mut DslValue,ValueError>{fields(value)?.iter_mut().find(|(name,_)|name==key).map(|(_,value)|value).ok_or_else(||invalid("Rewriting declared role missing"))}
fn axes(value:&mut DslValue,decode:bool)->Result<(),ValueError>{let axes=fields(value)?;if axes.len()!=2||axes.iter().any(|(axis,_)|axis!="x"&&axis!="y"){return Err(invalid("Rewriting layout fields"))}for(_,axis)in axes{*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}Ok(())}
fn jack(value:&mut DslValue,decode:bool)->Result<(),ValueError>{let camera=fields(member(value,"camera")?)?;if camera.len()!=3||camera.iter().any(|(key,_)|!["x","y","zoom"].contains(&key.as_str())){return Err(invalid("Rewriting Jack camera fields"))}for(_,axis)in camera{*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}Ok(())}
pub fn mutation(mut value:DslValue,decode:bool)->Result<DslValue,ValueError>{
 let kind=member(&mut value,"mutation")?.as_str().ok_or_else(||invalid("Rewriting mutation discriminator required"))?.to_owned();
 let roles:&[&str]=match kind.as_str(){"createRuleNode"|"changeRuleNode"=>&["node"],"createRuleEdge"|"changeRuleEdge"=>&["edge"],"deleteRuleNode"|"deleteRuleEdge"=>&["var"],"renameRuleVariable"=>&["from","to"],"editCondition"=>&["newCondition"],"setAssignment"=>&["assignment"],"removeAssignment"=>&["var","property"],"setParameterSpec"=>&["parameter"],"removeParameterSpec"=>&["name"],"changeStrategy"=>&["newStrategy"],"editWorkingGraph"=>&["newWorkingGraph"],"changeParameterBinding"=>&["key","newValue"],"removeParameterBinding"|"removeRuleLayoutPoint"=>&["key"],"changeRuleLayoutPoint"=>&["key","newPoint"],"dragRuleNodes"=>&["targets","dx","dy"],"setRuleLayoutPoints"=>&["points","cleared"],_=>return Err(invalid("Rewriting mutation discriminator unknown"))};
 let root=fields(&mut value)?;if root.iter().any(|(key,_)|key!="mutation"&&!roles.contains(&key.as_str()))||roles.iter().any(|role|*role!="newCondition"&&!root.iter().any(|(key,_)|key==role)){return Err(invalid("Rewriting mutation closed fields required"))}
 match kind.as_str(){"setParameterSpec"=>member_property(member(&mut value,"parameter")?,"default",decode)?,"editWorkingGraph"=>jack(member(&mut value,"newWorkingGraph")?,decode)?,"changeParameterBinding"=>member_property(&mut value,"newValue",decode)?,"changeRuleLayoutPoint"=>axes(member(&mut value,"newPoint")?,decode)?,"dragRuleNodes"=>{for key in["dx","dy"]{let axis=member(&mut value,key)?;*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}},"setRuleLayoutPoints"=>{let DslValue::Array(points)=member(&mut value,"points")? else{return Err(invalid("Rewriting layout points required"))};for point in points{let point_fields=fields(point)?;if point_fields.len()!=3||point_fields.iter().any(|(key,_)|!["key","x","y"].contains(&key.as_str())){return Err(invalid("Rewriting placement fields"))}for key in["x","y"]{let axis=member(point,key)?;*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}}},_=>{}}Ok(value)
}
fn jack_patch_form(value:&mut DslValue,decode:bool)->Result<(),ValueError>{if matches!(member(value,"camera")?,DslValue::Null){return Ok(())}jack(value,decode)}
fn delta_values(delta:&mut DslValue,set:impl Fn(&mut DslValue)->Result<(),ValueError>)->Result<(),ValueError>{let (DslValue::Array(_)|DslValue::Object(_))=member(delta,"entries")? else{return Err(invalid("Rewriting map delta entries required"))};for(_,entry)in fields(member(delta,"entries")?)?{let operation=member(entry,"operation")?;let kind=member(operation,"kind")?.as_str().ok_or_else(||invalid("Rewriting map delta operation required"))?;if kind=="set"{set(operation)?}}Ok(())}
fn rule_patch(value:&mut DslValue,decode:bool)->Result<(),ValueError>{let Some((_,parameters))=fields(value)?.iter_mut().find(|(key,_)|key=="parameters")else{return Ok(())};if matches!(parameters,DslValue::Null){return Ok(())}delta_values(parameters,|operation|member_property(member(operation,"value")?,"default",decode))}
pub fn patch_form(mut value:DslValue,decode:bool)->Result<DslValue,ValueError>{
 let root=fields(&mut value)?;if root.iter().any(|(key,_)|!["workingGraph","rule","parameterBindings","ruleLayout"].contains(&key.as_str())){return Err(invalid("Rewriting diff closed fields required"))}
 for(key,value)in root{if matches!(value,DslValue::Null){continue}match key.as_str(){"workingGraph"=>jack_patch_form(value,decode)?,"rule"=>rule_patch(value,decode)?,"parameterBindings"=>delta_values(value,|operation|member_property(operation,"value",decode))?,"ruleLayout"=>delta_values(value,|operation|axes(member(operation,"value")?,decode))?,_=>{}}}Ok(value)
}
pub fn convert(mut value:DslValue,decode:bool)->Result<DslValue,ValueError>{
 let root=fields(&mut value)?;if root.len()!=4||root.iter().any(|(key,_)|!["workingGraph","rule","parameterBindings","ruleLayout"].contains(&key.as_str())){return Err(invalid("Rewriting declared JSON closed parent fields required"))}
 for(key,value)in root{match key.as_str(){"workingGraph"=>{let camera=fields(value)?.iter_mut().find(|(name,_)|name=="camera").ok_or_else(||invalid("Rewriting Jack camera missing"))?;for(key,axis)in fields(&mut camera.1)?{if !["x","y","zoom"].contains(&key.as_str()){return Err(invalid("Rewriting Jack camera fields"))}*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}},"rule"=>*value=rule(std::mem::replace(value,DslValue::Null),decode)?,"parameterBindings"=>{for(_,value)in fields(value)?{*value=property(std::mem::replace(value,DslValue::Null),decode)?;}},"ruleLayout"=>{for(_,point)in fields(value)?{let axes=fields(point)?;if axes.len()!=2||axes.iter().any(|(axis,_)|axis!="x"&&axis!="y"){return Err(invalid("Rewriting layout fields"))}for(_,axis)in axes{*axis=word(std::mem::replace(axis,DslValue::Null),decode)?;}}},_=>{}}}Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    #[test]
    fn exact_property_json_translates_shared_wire_and_escaped_strings() {
        let mut fixture: DslValue = from_json_str(
            include_str!("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️exact-values.json"),
            JsonMemberPolicy::Reject,
        ).unwrap();
        let authored_tag = DslValue::String("~semio.property/v1~i:9007199254740993".into());
        let properties = [
            ("integer", take(&mut fixture, "integer").unwrap()),
            ("ref", take(&mut fixture, "reference").unwrap()),
            ("bytes", take(&mut fixture, "bytes").unwrap()),
            ("string", authored_tag.clone()),
        ];
        for (kind, value) in properties {
            let declared = typed_property(kind, "value", value);
            let wire = property(declared.clone(), true).unwrap();
            if kind == "string" { assert_ne!(wire, authored_tag); }
            assert_eq!(property(wire, false).unwrap(), declared);
        }
        let wrong = typed_property("bytes", "value", DslValue::Array(vec![DslValue::uint(256)]));
        assert!(property(wrong, true).is_err());
    }
}
