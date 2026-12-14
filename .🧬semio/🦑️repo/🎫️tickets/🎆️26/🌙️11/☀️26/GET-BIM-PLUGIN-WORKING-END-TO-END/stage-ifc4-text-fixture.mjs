import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-text-source-fixture-delta";
const old="e9d6ade9ba164c61105bc0408e8b1531195f86406f347822d4c101440e30404a",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"hosted-stdio-issued-ifc4-row-contract-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="            let expected: Vec<u64> = graph.instances.iter().map(|row| row.id).collect();";
const insert=`            {
                use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IssuedIfc4Text, IssuedIfc4TextKind};
                let expected_name = graph.instances.first().unwrap().entities.first().unwrap().0.as_bytes();
                let mut text = caller.turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4Text::new(&document, source, operation.canonical_base_revision, 0, 0, 0, IssuedIfc4TextKind::EntityName, cx))).unwrap().unwrap();
                assert!(text.is_some());
                let mut received = Vec::new();
                for _ in 0..expected_name.len() {
                    let byte = caller.turn(CLOSE_GRANT, |cx| Ok(text.as_mut().unwrap().prepare(&document, source, cx))).unwrap().unwrap().unwrap();
                    assert_eq!(caller.turn(CLOSE_GRANT, |cx| Ok(text.as_mut().unwrap().prepare(&document, source, cx))).unwrap().unwrap(), Some(byte));
                    received.push(byte);
                    assert!(caller.turn(CLOSE_GRANT, |cx| Ok(text.as_mut().unwrap().commit(&document, source, cx))).unwrap().unwrap());
                }
                assert_eq!(received, expected_name);
                assert!(caller.turn(CLOSE_GRANT, |cx| Ok(text.as_mut().unwrap().prepare(&document, source, cx))).unwrap().unwrap().is_none());
                assert!(caller.turn(CLOSE_GRANT, |cx| Ok(text.as_mut().unwrap().prepare(&document, other, cx))).unwrap().is_err());
                while text.is_some() {
                    caller.retirement_turn(CLOSE_GRANT, |cx| Ok(IssuedIfc4Text::close_slot(&mut text, &document, source, cx))).unwrap().unwrap();
                }
            }
`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
