import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-funded-part21-leaf-delta";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");let s=await readFile(path,"utf8"),live=hash(s);
const a="/// 📥️ Builds an `IfcSnapshot` from a parsed generic Part-21 graph.";
const insert=`/// 🧮️ Materializes a fixed-size Part-21 leaf into an IFC4 value under the caller's grant.
/// The caller must authenticate and lend the source value during this same turn.
pub fn receive_part21_fixed_leaf(
    source: &Part21Value,
    target: &mut Option<IfcValue>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 value receiving cancelled")); }
    if target.is_some() { return Err(ValueError::invariant("IFC4 value receiver is occupied")); }
    let value = match source {
        Part21Value::Unset => IfcValue::Unset,
        Part21Value::Derived => IfcValue::Derived,
        Part21Value::Int(value) => IfcValue::Integer(*value),
        Part21Value::Ref(value) => IfcValue::Reference(*value),
        Part21Value::List(items) if items.is_empty() => IfcValue::Aggregate(Vec::new()),
        _ => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "IFC4 value needs a variable-size receiver")),
    };
    if !cx.charge_retained_item(std::mem::size_of::<Option<IfcValue>>(), 0, 0)? { return Ok(false); }
    *target = Some(value);
    Ok(true)
}

#[cfg(test)]
mod fixed_leaf_receiving_contract {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn fixed_values_require_one_funded_item_and_preserve_the_typed_value() {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 16 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, || Some(1), 1000, 64);
        let cases = [
            (Part21Value::Unset, IfcValue::Unset),
            (Part21Value::Derived, IfcValue::Derived),
            (Part21Value::Int(-7), IfcValue::Integer(-7)),
            (Part21Value::Ref(42), IfcValue::Reference(42)),
            (Part21Value::List(Vec::new()), IfcValue::Aggregate(Vec::new())),
        ];
        for (source, expected) in cases {
            let mut output = None;
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
            assert!(!caller.turn(denied, |cx| Ok(receive_part21_fixed_leaf(&source, &mut output, cx))).unwrap().unwrap());
            assert!(output.is_none());
            assert!(caller.turn(grant, |cx| Ok(receive_part21_fixed_leaf(&source, &mut output, cx))).unwrap().unwrap());
            assert_eq!(output.take(), Some(expected));
        }
        let mut output = None;
        assert!(caller.turn(grant, |cx| Ok(receive_part21_fixed_leaf(&Part21Value::Str("x".into()), &mut output, cx))).unwrap().is_err());
        assert!(output.is_none());
        caller.retire(stock);
    }
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,live,next]]);await writeFile(join(d,"updates.json"),u);await writeFile(join(d,"preimages.json"),JSON.stringify([[path,live]]));console.log(JSON.stringify({stage,object:next,manifest:hash(u),live}));
