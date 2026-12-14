import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-owned-utf8-contract-fixture-delta";
const old="1cdf3972f7a95f6ef241b07f188ef5dde102cee8f12cc3ce3b47a7b9fdfa52d5",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-owned-utf8-receiver-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="    #[test]\n    fn fixed_values_require_one_funded_item_and_preserve_the_typed_value() {";
const insert=`    #[test]
    fn owned_utf8_receives_in_bounded_turns_and_retires_partial_output() {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 16 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, || Some(1), 1000, 64);
        let source = "01234567890123456789012345678901234567890123456789012345678ä012345678901234567890123456789";
        let mut owner = caller.turn(grant, |cx| Ok(Ifc4OwnedTextReceiver::new(source, cx))).unwrap().unwrap();
        assert!(owner.is_some());
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert!(!caller.turn(denied, |cx| Ok(owner.as_mut().unwrap().step(source, cx))).unwrap().unwrap());
        assert!(owner.as_ref().unwrap().buffer.original().is_none());
        let mut done = false;
        for _ in 0..16 {
            if caller.turn(grant, |cx| Ok(owner.as_mut().unwrap().step(source, cx))).unwrap().unwrap() { done = true; break; }
        }
        assert!(done);
        assert_eq!(owner.as_ref().unwrap().buffer.original(), Some(source));
        let other = source.to_owned();
        assert!(caller.turn(grant, |cx| Ok(owner.as_mut().unwrap().step(other.as_str(), cx))).unwrap().is_err());
        while owner.is_some() {
            caller.retirement_turn(grant, |cx| Ok(Ifc4OwnedTextReceiver::close_slot(&mut owner, cx))).unwrap().unwrap();
        }
        caller.retire(stock);
    }

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
