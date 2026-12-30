import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";

const root=process.cwd();
const admission=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission");
const source=readFileSync(join(admission,"🔁️reinstall/🦀️.rs"),"utf8");
const policy=JSON.parse(readFileSync(join(admission,"🧬️schema/🔁️reinstall.json"),"utf8"));
const flux=JSON.parse(readFileSync(join(admission,"🔁️reinstall/✈️flight/../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌬️source-in-flux/🧬️schema/🔣️.json"),"utf8")).definitions.Policy.const;
const required=(pattern:RegExp)=>[...new Set([...source.matchAll(pattern)].map(row=>row[1]!))].sort();
const validate=(value:unknown,keys:string[])=>new Ajv({strict:false}).compile({type:"object",required:keys,properties:Object.fromEntries(keys.map(key=>[key,{type:"integer",minimum:0}]))})(value);

test("reinstall numeric references are present in the policy",()=>{
 expect(validate(policy,required(/(?<![\w:])number\("([^"]+)"\)/gu))).toBe(true);
});

test("reinstall flux references are present in the shared policy",()=>{
 expect(validate(flux,required(/flight::flux_number\("([^"]+)"\)/gu))).toBe(true);
});
