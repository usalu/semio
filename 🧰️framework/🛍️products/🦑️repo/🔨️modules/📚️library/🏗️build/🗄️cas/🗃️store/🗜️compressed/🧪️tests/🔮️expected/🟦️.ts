/** 🔮️ Contract: a store with compressed targets asks for the room a file is expected to take, asks for the rest before it writes much more than that, and leaves nothing when that is refused. */
import {afterAll,expect,test} from "bun:test";
import {createHash,randomBytes} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasGuardV1,type CasGuardV1} from "../../../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../🟦️.ts";
import {CAS_COMPRESSED_POLICY_V1,createCompressedCasTargetsV1,createPlainCasTargetsV1} from "../../🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(artifacts,{recursive:true});
const base=mkdtempSync(join(artifacts,"cas-expected-")),mac=process.platform==="darwin",open:{close():Promise<void>}[]=[];
afterAll(async()=>{for(const targets of open)await targets.close();rmSync(base,{recursive:true,force:true});});
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex"),text=(length:number,mark:string):Buffer=>Buffer.alloc(length,`${mark} _ZN5semio9framework5value17h0123456789abcdefE\0`);
const pieces=function*(content:Uint8Array){for(let at=0;at<content.length;at+=65536)yield content.subarray(at,at+65536);};
function watched(name:string){
 const root=join(base,name),asked:number[]=[],own=createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0}),state={refuseFrom:Infinity};
 const guard:CasGuardV1={...own,admit:(bytes,...rest)=>{asked.push(bytes);return asked.length>=state.refuseFrom?Promise.reject(Error("no room")):own.admit(bytes,...rest);}};
 return{root,asked,guard,state};
}

test("a plain store asks for the plain size, once",async()=>{
 const {root,asked,guard}=watched("plain"),store=createCasStoreV1({root,guard,targets:Promise.resolve(createPlainCasTargetsV1())}),content=randomBytes(300000);
 expect((await store.putChecked(pieces(content),{hash:sha(content),size:content.length})).outcome).toBe("created");
 expect(asked).toEqual([content.length]);
});

test.skipIf(!mac)("a compressing store learns what files take, and a file that takes more is admitted again before the rest is written",async()=>{
 const {root,asked,guard,state}=watched("learning"),targets=createCompressedCasTargetsV1({root});open.push(await targets);
 const store=createCasStoreV1({root,guard,targets}),put=(content:Uint8Array)=>store.putChecked(pieces(content),{hash:sha(content),size:content.length});
 for(let index=0;index<CAS_COMPRESSED_POLICY_V1.expectedAfterFiles;index++)await put(text(200000,String(index)));
 expect(asked).toEqual(Array(CAS_COMPRESSED_POLICY_V1.expectedAfterFiles).fill(200000));
 asked.length=0;await put(text(2000000,"known"));
 expect(asked.length).toBe(1);expect(asked[0]!).toBeLessThan(1000000);
 asked.length=0;const noise=randomBytes(2000000);
 expect((await put(noise)).outcome).toBe("created");
 expect(asked.length).toBe(2);expect(asked[0]!).toBeLessThan(1000000);expect(asked[0]!+asked[1]!).toBeGreaterThan(1500000);
 asked.length=0;state.refuseFrom=2;const refused=randomBytes(2000000);
 await expect(put(refused)).rejects.toThrow("no room");
 expect(existsSync(store.objectPath(sha(refused)))).toBe(false);expect(readdirSync(join(root,"v1","t"))).toEqual([]);
});
