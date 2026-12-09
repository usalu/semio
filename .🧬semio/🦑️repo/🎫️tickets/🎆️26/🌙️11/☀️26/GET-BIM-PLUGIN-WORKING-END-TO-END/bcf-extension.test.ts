import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {resolve} from "node:path";
import fixture from "./bcf-extension-fixture.json" with {type:"json"};
import definition from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/📜️artifact-definition.json" with {type:"json"};
import {stdioArtifactLedger} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗄️stdio-ledger/🟦️.ts";
import {resolveFormatV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧭️format-resolution/🟦️.ts";

test("exported BCF suffix resolves against the registered representation",()=>{
 const row=definition.representations[0]!;const claims=[{kindId:"s.stdio.bcf@2.1",shortId:"bcf",aliases:row.aliases,mimes:row.mimes,extensions:row.extensions}];
 const oracle=spawnSync("python3",["-c",'import json,sys,pathlib; x=json.load(sys.stdin); print(json.dumps([next((c["kindId"] for c in x["claims"] if pathlib.PurePath(r["filename"].lower()).suffix in c["extensions"]),None) for r in x["cases"]]))'],{input:JSON.stringify({claims,cases:fixture.cases}),encoding:"utf8"});
 expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.expected));
 for(const row of fixture.cases)expect(resolveFormatV1(claims,{fileName:row.filename,mime:row.mime})?.format.kindId??null).toBe(row.expected);
 const source=readFileSync(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs"),"utf8");
 expect(source).toContain('extension: ".bcfzip"');
});

test("the BCF registration satisfies the full stdio ledger",()=>{expect(()=>stdioArtifactLedger(process.cwd())).not.toThrow();});

test("the stdio format fixture matches the registered BCF suffix",()=>{const fixture=JSON.parse(readFileSync(resolve("🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/🧫️fixtures/🧭️format-resolution/🔣️.json"),"utf8"));const rows=Object.values(fixture).flatMap(value=>Array.isArray(value)?value:[]);expect(rows.some((row:any)=>row.artifact==="bcf"&&JSON.stringify(row.extensions)===JSON.stringify(definition.representations[0]!.extensions))).toBe(true);});
