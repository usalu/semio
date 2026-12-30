import { strict as assert } from "node:assert";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { parseTree, type Node } from "jsonc-parser";
import Parser from "web-tree-sitter";
import { createTwoFilesPatch, applyPatch } from "diff";
const schema=await Bun.file(new URL("./natural-json-grammar-seam.schema.json",import.meta.url)).json();
const fixture=await Bun.file(new URL("./natural-json-grammar-seam.json",import.meta.url)).json();
const valid=new Ajv({allErrors:true}).compile(schema);assert.ok(valid(fixture),JSON.stringify(valid.errors));
const duplicate=(node:Node):boolean=>{if(node.type==="object"){const names=new Set<string>();for(const member of node.children??[]){const key=String(member.children?.[0]?.value);if(names.has(key))return true;names.add(key)}}return (node.children??[]).some(duplicate)};
const observed=[];for(const c of fixture.cases){const bytes=c.bytes?new Uint8Array(c.bytes):new TextEncoder().encode(c.text);let text:string;try{text=new TextDecoder("utf-8",{fatal:true}).decode(bytes)}catch{assert.equal(c.expect,"utf8");observed.push([c.id,"utf8"]);continue}const errors:any[]=[];const tree=parseTree(text,errors,{disallowComments:true,allowTrailingComma:false});const actual=errors.length||!tree?"syntax":duplicate(tree)?"duplicate":"accept";assert.equal(actual,c.expect,c.id);if(actual==="accept")assert.doesNotThrow(()=>JSON.parse(text));observed.push([c.id,actual]);}
const path="🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧾️receipt/🧪️tests/🦀️.rs";const old=await Bun.file(path).text();
const test=`
#[test]
fn contiguous_json_grammar_progress_and_cancelled_prefixes_keep_the_original_source() {
    crate::warm();
    let law: serde_json::Value = serde_json::from_str(crate::text("📥️decode/🧾️receipt/🧪️tests/🧫️fixtures/⚠️frontier.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 256 };
    let close_grant = RetainedCloneGrant { maximum_items: 1, ..grant };
    let maximum = law["maximumTurns"].as_u64().unwrap();
    let scalar = law["sources"][0].as_str().unwrap();
    let long = format!("[{}]", vec![scalar; 64].join(","));
    for source in [long.as_str()] {
        let oracle: serde_json::Value = serde_json::from_str(source).unwrap();
        for cut in [0usize, 1, 4, 7, usize::MAX] {
            let pointer = source.as_ptr();
            let mut parser = JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);
            let accepts = Cell::new(true);
            let mut accepted = |_| accepts.get();
            let mut control = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new_retained(&mut accepted);
            let mut output = None;
            let mut previous = (0, 0);
            for turn in 0..maximum {
                if turn as usize == cut { break }
                let result = crate::fx(grant, |effect| parser.step_owned_source(source.as_bytes(), 8, &mut control, effect));
                assert_eq!(source.as_ptr(), pointer);
                assert!(parser.position() >= previous.0 && parser.validated_position() >= previous.1);
                assert!(parser.last_turn_work() <= 8);
                assert!(parser.normal_step_progress().fits(grant));
                previous = (parser.position(), parser.validated_position());
                if let Some(value) = result.unwrap() { output = Some(value); break }
            }
            if cut != usize::MAX {
                assert!(output.is_none(), "cut must precede completion");
                if cut > 0 { assert!(previous.1 > 0); }
                accepts.set(false);
                let canceled = crate::fx(grant, |effect| parser.step_owned_source(source.as_bytes(), 8, &mut control, effect)).unwrap_err();
                assert!(matches!(&canceled, JsonError::Native(error) if error.kind() == ValueRefusalKind::Canceled));
                assert_eq!((parser.position(), parser.validated_position()), previous);
                let mut incoming = Some(canceled);
                let mut owner = Some(crate::fx(close_grant, |effect| semio_framework_value::admit_owned_retirement(&mut incoming, effect)).result.unwrap().unwrap().0);
                assert!(incoming.is_none());
                for _ in 0..maximum { if owner.is_none() { break } crate::fp(close_grant, |effect| semio_framework_value::close_factory_ticket(&mut owner, close_grant.maximum_copy_bytes, effect)).result.unwrap(); }
                assert!(owner.is_none());
            }
            if cut == usize::MAX {
                let value = output.as_ref().expect("full original input completes");
                assert_eq!(serde_json::from_str::<serde_json::Value>(&to_json_string(value)).unwrap(), oracle);
            }
            close(JsonSourceCursor::from_grammar(source, parser), close_grant, maximum);
            if let Some(value) = output {
                let mut incoming = Some(value);
                let mut owner = Some(crate::fx(close_grant, |effect| semio_framework_value::admit_owned_retirement(&mut incoming, effect)).result.unwrap().unwrap().0);
                assert!(incoming.is_none());
                for _ in 0..maximum {
                    if owner.is_none() { break }
                    crate::fp(close_grant, |effect| semio_framework_value::close_factory_ticket(&mut owner, close_grant.maximum_copy_bytes, effect)).result.unwrap();
                }
                assert!(owner.is_none());
            }
        }
    }
}
`;
const next=old+test;
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));assert.ok(!parser.parse(next).rootNode.hasError());
const patch=createTwoFilesPatch("a/"+path,"b/"+path,old,next,"","",{context:3}).replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(old,patch,{fuzzFactor:0}),next);
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");await writeFile(fileURLToPath(new URL("./natural-json-grammar-seam.patch",import.meta.url)),patch);console.log(JSON.stringify({oracle:"jsonc-parser and JSON.parse",observed,grammar:"tree-sitter-rust",path,pre:hash(old),post:hash(next),patch:hash(patch)}));
