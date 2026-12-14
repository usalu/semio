
import {mkdirSync, writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {homedir} from "node:os";
import {join} from "node:path";
const generated=join(import.meta.dir,"🗑️generated");
const source=join(generated,"house-ifc4-reusable-raw-token-page-delta");
const name="house-ifc4-raw-token-actual-retained-receipt-delta";
const stage=join(generated,name);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const edits=[];
for(const [path,live,,before] of await Bun.file(join(source,"updates.json")).json()) {
    if(!path.endsWith("token-bytes.rs")&&!path.endsWith("token-bytes-test.rs"))continue;
    const old=await Bun.file(join(source,"objects",before)).text();
    if(hash(old)!==before)throw Error("Raw buffer preimage mismatch");
    let next;
    if(path.endsWith("token-bytes.rs")) {
        const original="if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), N, 0)? { return Ok(None); }";
        next=old.replace("use semio_framework_value::{ValueError, ValueRefusalKind};","use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};").replace(original,[
            "let grant = cx.retained_grant();",
            "        let copied_bytes = std::mem::size_of::<Option<Self>>();",
            "        let quoted = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes: N, ..Default::default() };",
            "        if grant.maximum_depth == 0 || !quoted.fits(grant) || !cx.charge_work_unit() { return Ok(None); }"
        ].join("\n")).replace(
            'if bytes.capacity() != N { return Err(ValueError::invariant("Part21 token allocation exceeded its reservation").into()); }',
            [
                "let receipt = RetainedCloneProgress { retained_capacity_bytes: bytes.capacity(), ..quoted };",
                "        if !receipt.fits(grant) {",
                '            let error = ValueError::invariant("Part21 token allocation exceeded its reservation").with_retained_progress(receipt);',
                "            return Err(OriginalTurnFailure::debit_original(error, cx));",
                "        }",
                "        cx.consume_retained(receipt)?;"
            ].join("\n")
        );
        if(next.includes(original)||!next.includes("cx.consume_retained(receipt)"))throw Error("Raw buffer accounting replacement failed");
    } else {
        const prior="        let mut receiver = caller.turn(one(), |cx| OriginalPart21TokenBytes::<64>::admit(7, cx)).unwrap();";
        const caseText=[
            "        let input_grant = RetainedCloneGrant { maximum_capacity_bytes: 63, ..one() };",
            "        assert!(caller.turn(input_grant, |cx| OriginalPart21TokenBytes::<64>::admit(7, cx)).unwrap().is_none());",
            prior
        ].join("\n");
        next=old.replace(prior,caseText);
    }
    if(next===old)throw Error("Unchanged source");
    const fmt=Bun.which("rustfmt")??join(process.env.CARGO_HOME??join(homedir(),".cargo"),"bin",process.platform==="win32"?"rustfmt.exe":"rustfmt");
    const check=Bun.spawnSync([fmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(next)});
    if(check.exitCode!==0)throw Error(check.stderr.toString());
    edits.push({row:[path,live,before,hash(next)],next});
}
if(edits.length!==2)throw Error("Unexpected raw edits");
mkdirSync(stage);
mkdirSync(join(stage,"objects"));
for(const {row,next} of edits)writeFileSync(join(stage,"objects",row[3]),next,{flag:"wx"});
const manifest=JSON.stringify(edits.map(x=>x.row),null,2)+"\n";
writeFileSync(join(stage,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({stage:name,manifest:hash(manifest)}));
