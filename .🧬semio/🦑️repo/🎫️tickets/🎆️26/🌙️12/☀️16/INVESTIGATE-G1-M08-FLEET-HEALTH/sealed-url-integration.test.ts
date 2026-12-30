import {afterAll, expect, test} from "bun:test";
import {mkdir, mkdtemp, rm, writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {sealCodeV1, verifyCodeSnapshotV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts";

const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const root=await mkdtemp(join(generated,"sealed-url-"));
afterAll(async()=>{await rm(root,{recursive:true,force:true});});

test("a sealed entry loads a transitive literal URL asset",async()=>{
 const moduleRoot=join(root,"module"),shared=join(root,"shared");
 await mkdir(moduleRoot,{recursive:true});
 await mkdir(shared,{recursive:true});
 await writeFile(join(moduleRoot,"🟦️.ts"),"export {value} from '../shared/load.mjs';\n");
 await writeFile(join(shared,"load.mjs"),"import {readFileSync} from 'node:fs'; export const value=JSON.parse(readFileSync(new URL('./asset.json', import.meta.url),'utf8')).value;\n");
 await writeFile(join(shared,"asset.json"),'{"value":"captured"}\n');
 const digest="a".repeat(64);
 const seal=await sealCodeV1({root,moduleRoot,digest,digestOf:async()=>digest});
 expect(seal.reason).toBeNull();
 expect(seal.directory).not.toBeNull();
 const directory=seal.directory!;
 expect(await verifyCodeSnapshotV1(directory)).toBeNull();
 expect((await import(pathToFileURL(join(directory,"files","module","🟦️.ts")).href)).value).toBe("captured");
});
