import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-issued-ifc4-row-contract-fixture-delta";
const old="2745b464250f85198fe708f46449a177c672ac7b45a831a038721ac8488cd568",live="ecbd63cfb849d0e3451e1661b1480da5faeed09cab2de5cb93b922e158d0fe35";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");
if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-bcf-all-openings-64-roof-space-scoped-product-fixture","objects",old),"utf8");if(hash(s)!==old)throw Error("canonical object changed");
const a='        assert!(document.document_for_issued_source(other).is_err());\n';
const add=`
        if schema == Schema::Ifc4 {
            let expected: Vec<u64> = graph.instances.iter().map(|row| row.id).collect();
            for (ordinal, id) in expected.iter().copied().enumerate() {
                let actual = caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(source, operation.canonical_base_revision, ordinal, cx).map(|row| row.map(|row| row.map(|row| row.id)))))
                    .expect("issued row turn").expect("issued row source");
                assert_eq!(actual, Some(Some(id)));
            }
            let end = caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(source, operation.canonical_base_revision, expected.len(), cx).map(|row| row.map(|row| row.map(|row| row.id)))))
                .expect("issued row end turn").expect("issued row end");
            assert_eq!(end, Some(None));
            assert!(caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(source, operation.canonical_base_revision, expected.len() + 1, cx).map(|row| row.map(|row| row.map(|row| row.id))))).unwrap().is_err());
            assert!(caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(other, operation.canonical_base_revision, 0, cx).map(|row| row.map(|row| row.map(|row| row.id))))).unwrap().is_err());
            assert!(caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(source, [8; 32], 0, cx).map(|row| row.map(|row| row.map(|row| row.id))))).unwrap().is_err());
        } else {
            assert!(caller.turn(CLOSE_GRANT, |cx| Ok(document.ifc4_row_for_issued_source(source, operation.canonical_base_revision, 0, cx).map(|row| row.map(|row| row.map(|row| row.id))))).unwrap().is_err());
        }
`;
if(s.split(a).length!==2)throw Error("fixture anchor");s=s.replace(a,a+add);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
