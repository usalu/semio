import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,realpathSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/origin.json" with {type:"json"};
import {componentOriginIdentityV1} from "../🧭️origin/🟦️.ts";
import {acquirePooledLaneV1} from "../../🏊️pool/🟦️.ts";
import {enterLaneV1,readLaneV1} from "../../🟦️.ts";

test("physical source identity persists on a short pooled lane and cannot be changed",async()=>{const parent=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated"),root=mkdtempSync(join(parent,"short-origin-"));try{const cache=join(root,"u"),a=join(root,"a"),b=join(root,"b");mkdirSync(a);mkdirSync(b);const first=componentOriginIdentityV1(a),second=componentOriginIdentityV1(b);expect(first.digest).toBe(createHash("sha256").update(realpathSync(a)).digest("hex"));expect(new Ajv({strict:true}).validate(schema,first)).toBe(true);const take=(origin:string)=>acquirePooledLaneV1(cache,{crates:["x"],workspace:root,origin,quotaBytes:1e9});const one=await take(first.digest),oneId=one.paths.id;expect(one.paths.build).toBe(one.paths.base);expect(readLaneV1(cache,oneId)?.origin).toBe(first.digest);one.release();const two=await take(second.digest);expect(two.paths.id).not.toBe(oneId);two.release();const again=await take(first.digest);expect(again.paths.id).toBe(oneId);again.release();const generic=await acquirePooledLaneV1(cache,{crates:["x"],workspace:root,quotaBytes:1e9});expect([oneId,two.paths.id]).not.toContain(generic.paths.id);generic.release();expect(()=>enterLaneV1(cache,oneId,undefined,["x"],undefined,root,second.digest)).toThrow("origin");}finally{rmSync(root,{recursive:true,force:true});}});

test("component driver carries selected source into the pooled origin owner",()=>{const lane=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),driver=readFileSync(new URL("../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url),"utf8");expect(lane).toContain("componentOriginIdentityV1(options.sourceRoot).digest");expect(lane).toContain("target:lane.paths.target,build:lane.paths.build");expect(driver).toContain("workspace:repoRoot,sourceRoot,crates:");});
