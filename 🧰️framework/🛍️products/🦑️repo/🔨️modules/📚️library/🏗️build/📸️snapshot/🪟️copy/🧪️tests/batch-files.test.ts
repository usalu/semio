import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import wire from "../🧬️schema/batch-files.json" with {type:"json"};
import fixture from "./batch-files.json" with {type:"json"};

const binary=process.env.SEMIO_NATIVE_COPY_TEST_REPO;
const oracle=fileURLToPath(new URL("./batch-files-oracle.py",import.meta.url));
const scratch=(run:(root:string)=>void)=>()=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"batch-files-"));try{run(root);}finally{rmSync(root,{recursive:true,force:true});}};
const independent=(...args:string[])=>{const output=Bun.spawnSync([requireTestToolV1("python"),oracle,...args]);expect(output.exitCode,output.stderr.toString()).toBe(0);return JSON.parse(output.stdout.toString());};
const request=(root:string,paths:string[],target="target")=>({version:wire.definitions.Request.properties.version.const,source:join(root,"source"),target:join(root,target),paths,retries:fixture.retries});
const run=(input:unknown)=>Bun.spawnSync([binary!,wire.definitions.Protocol.const.argument],{stdin:Buffer.from(JSON.stringify(input))});

test("the independent filesystem fixture starts unchanged",scratch(root=>{
 const setup=independent("setup",root);expect(setup.paths.length).toBeGreaterThan(0);
 expect(independent("unchanged",root)).toEqual({operation:"unchanged",verified:true});
}));

test.skipIf(!binary)("native batch preserves physical file, link and identity contract",scratch(root=>{
 const setup=independent("setup",root),expected={version:wire.definitions.Request.properties.version.const,results:setup.results},result=run(request(root,setup.paths));
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 const answer=JSON.parse(result.stdout.toString());expect(answer).toEqual(expected);
 const evidence=join(root,"reply.json");writeFileSync(evidence,JSON.stringify(answer));
 expect(independent("verify",root,evidence)).toEqual({operation:"verify",verified:true});
}));

test.skipIf(!binary)("duplicate and overlapping paths are refused before mutation",()=>{
 for(const row of fixture.invalidRequests)scratch(root=>{
  independent("setup",root);const result=run(request(root,row.paths));
  expect(result.exitCode,row.id).not.toBe(0);
  expect(independent("unchanged",root)).toEqual({operation:"unchanged",verified:true});
 })();
});

test.skipIf(!binary)("invalid and overlapping destination roots are refused before mutation",()=>{
 for(const target of fixture.invalidTargets)scratch(root=>{
  const setup=independent("setup",root);if(target==="target-root-link"&&!setup.symlinks)return;
  const result=run(request(root,["ordinary.txt"],target));
  expect(result.exitCode,target).not.toBe(0);
  expect(independent("unchanged",root)).toEqual({operation:"unchanged",verified:true});
 })();
});


test.skipIf(!binary)("missing and symlinked source roots are refused before mutation",()=>{
 for(const source of fixture.invalidSources)scratch(root=>{
  const setup=independent("setup",root);if(source==="source-root-link"&&!setup.symlinks)return;
  const result=run({...request(root,["ordinary.txt"]),source:join(root,source)});
  expect(result.exitCode,source).not.toBe(0);
  expect(independent("unchanged",root)).toEqual({operation:"unchanged",verified:true});
 })();
});
