/** 🟢️ Contract: a release published as a green generation is adopted by another machine of the fleet instead of a build, the adoption places both files verified or none, and nothing is adopted without an eligible generation.
 * @see ../../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {fleetFetchContextV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1,greenReceiptsV1,greenTripleV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {adoptGreenRepoReleaseV1,greenInstalledV1,publishGreenRepoReleaseV1} from "../prev-green.ts";

const roots:string[]=[],repoRoot=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const scratch=():string=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"green-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const release=(directory:string,body:string)=>{
 mkdirSync(directory,{recursive:true});
 const binary=join(directory,"repo"),text=JSON.stringify({version:1,binary:{name:"repo",sha256:sha(body),bytes:body.length}})+"\n";
 writeFileSync(binary,body,{mode:0o755});writeFileSync(join(directory,"release-source.json"),text);
 return binary;
};
const context=(store:string,now:number)=>fleetFetchContextV1({},repoRoot,{storeRoot:store,remote:undefined,now:()=>now});

test("a published release is adopted by a machine that has none, byte for byte",async()=>{
 if(greenTripleV1()===undefined)return;
 const store=scratch(),home=scratch(),first=release(join(scratch(),"r"),"native-one"),second=join(scratch(),"r","repo");
 const published=await publishGreenRepoReleaseV1({binary:first,context:context(store,1000),generation:sha("generation-one")});
 expect(published?.binary.sha256).toBe(sha("native-one"));
 expect(greenReceiptsV1(store,greenTripleV1()!).map(row=>row.generation)).toEqual([sha("generation-one")]);
 const adopted=await adoptGreenRepoReleaseV1({binary:second,context:context(store,2000),home,check:()=>{}});
 expect(adopted.state).toBe("adopted");
 expect(readFileSync(second,"utf8")).toBe("native-one");
 expect(statSync(second).mode&0o111).not.toBe(0);
 expect(readFileSync(join(second,"..","release-source.json"),"utf8")).toBe(readFileSync(join(first,"..","release-source.json"),"utf8"));
 expect((await adoptGreenRepoReleaseV1({binary:second,context:context(store,3000),home,check:()=>{}})).state).toBe("adopted");
});

test("nothing is adopted without an eligible generation: an empty store, an expired receipt, a mismatching release",async()=>{
 if(greenTripleV1()===undefined)return;
 const store=scratch(),home=scratch(),target=join(scratch(),"repo");
 expect((await adoptGreenRepoReleaseV1({binary:target,context:context(store,1000),home,check:()=>{}})).state).toBe("build");
 const binary=release(join(scratch(),"r"),"native-two");
 await publishGreenRepoReleaseV1({binary,context:context(store,1000),generation:sha("generation-two")});
 expect((await adoptGreenRepoReleaseV1({binary:target,context:context(store,1000+GREEN_GENERATION_POLICY_V1.maximumAgeMilliseconds+1),home,check:()=>{}})).state).toBe("build");
 expect(existsSync(target)).toBe(false);
 const wrong=release(join(scratch(),"r"),"native-three");
 writeFileSync(join(wrong,"..","release-source.json"),JSON.stringify({version:1,binary:{name:"repo",sha256:sha("other"),bytes:5}}));
 expect(await publishGreenRepoReleaseV1({binary:wrong,context:context(store,5000),generation:sha("generation-three")})).toBeUndefined();
});

test("a cancelled run throws instead of falling back to a build",async()=>{
 if(greenTripleV1()===undefined)return;
 const store=scratch(),binary=release(join(scratch(),"r"),"native-four");
 await publishGreenRepoReleaseV1({binary,context:context(store,1000),generation:sha("generation-four")});
 await expect(adoptGreenRepoReleaseV1({binary:join(scratch(),"repo"),context:context(store,2000),home:scratch(),check:()=>{throw Error("cancelled");}})).rejects.toThrow("cancelled");
});

test("an unreadable installation is no installed generation",()=>{
 expect(greenInstalledV1(scratch(),{})).toBeUndefined();
});
