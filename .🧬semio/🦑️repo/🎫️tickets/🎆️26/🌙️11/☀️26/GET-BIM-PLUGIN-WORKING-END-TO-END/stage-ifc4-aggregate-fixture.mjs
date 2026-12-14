import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-bounded-aggregate-fixture-delta";
const old="cf2d43eeec2fa3d703b585c289c6cdb12c2cacdad13ecc3e429be2e8f56a7f0f",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-bounded-aggregate-receiver-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="    #[test]\n    fn fixed_values_require_one_funded_item_and_preserve_the_typed_value() {";
const insert=`    #[test]
    fn bounded_aggregate_moves_funded_children_and_retires_output() {
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        let one = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
        let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, || Some(1), 1000, 64);
        let mut owner = caller.turn(one, |cx| Ok(Ifc4AggregateReceiver::new(2, cx))).unwrap().unwrap();
        assert!(owner.is_some());
        let denied = RetainedCloneGrant { maximum_items: 0, ..one };
        assert!(!caller.turn(denied, |cx| Ok(owner.as_mut().unwrap().reserve(cx))).unwrap().unwrap());
        for _ in 0..8 { if caller.turn(one, |cx| Ok(owner.as_mut().unwrap().reserve(cx))).unwrap().unwrap() { break; } }
        for source in [Part21Value::Int(-7), Part21Value::Ref(42)] {
            let mut child = None;
            assert!(caller.turn(one, |cx| Ok(receive_part21_fixed_leaf(&source, &mut child, cx))).unwrap().unwrap());
            assert!(!caller.turn(denied, |cx| Ok(owner.as_mut().unwrap().push(&mut child, cx))).unwrap().unwrap());
            assert!(child.is_some());
            assert!(caller.turn(one, |cx| Ok(owner.as_mut().unwrap().push(&mut child, cx))).unwrap().unwrap());
            assert!(child.is_none());
        }
        let output = caller.turn(one, |cx| Ok(owner.as_mut().unwrap().take(cx))).unwrap().unwrap().expect("complete IFC4 aggregate");
        assert_eq!(output, IfcValue::Aggregate(vec![IfcValue::Integer(-7), IfcValue::Reference(42)]));
        let mut output = ControlledRetirement::retain(output);
        while !output.terminal_is_empty() {
            caller.retirement_turn(stock, |cx| {
                let demand = output.selected_demand(stock.maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| output.step(effect.grant().maximum_copy_bytes, effect))
            }).unwrap();
        }
        while owner.is_some() {
            caller.retirement_turn(stock, |cx| Ok(Ifc4AggregateReceiver::close_slot(&mut owner, cx))).unwrap().unwrap();
        }
        let mut partial = caller.turn(one, |cx| Ok(Ifc4AggregateReceiver::new(2, cx))).unwrap().unwrap();
        for _ in 0..8 { if caller.turn(one, |cx| Ok(partial.as_mut().unwrap().reserve(cx))).unwrap().unwrap() { break; } }
        let mut child = None;
        assert!(caller.turn(one, |cx| Ok(receive_part21_fixed_leaf(&Part21Value::Int(9), &mut child, cx))).unwrap().unwrap());
        assert!(caller.turn(one, |cx| Ok(partial.as_mut().unwrap().push(&mut child, cx))).unwrap().unwrap());
        while partial.is_some() {
            caller.retirement_turn(stock, |cx| Ok(Ifc4AggregateReceiver::close_slot(&mut partial, cx))).unwrap().unwrap();
        }
        caller.retire(stock);
    }

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
