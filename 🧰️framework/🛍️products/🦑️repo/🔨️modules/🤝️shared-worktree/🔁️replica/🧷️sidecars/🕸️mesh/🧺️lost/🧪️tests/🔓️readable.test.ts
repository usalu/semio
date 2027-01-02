/** 🔓️ Contract: `listing` and `read` look into the folders below `.cache` that `Policy.lost.readable` names and into nothing else there, and `sweep-lost` moves nothing out of them; the vectors are `readable` of the JSON fixture, checked by the Python oracle too.
 * @see ../🟨️.mjs
 * @see ./🧫️fixtures/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{lostListV1,lostPathVerdictV1,lostReadV1}from"../🟨️.mjs";
import{meshPolicyV1}from"../../🟨️.mjs";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

const scratch:string[]=[],policy=vectors.policy as never,{tree,verdicts,read,listing,sweep}=vectors.readable;
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const build=()=>{const root=mkdtempSync(join(tmpdir(),"semio-readable-"));scratch.push(root);for(const row of tree){const file=join(root,...row.path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}return root;};

test("only a named folder and what lies below it is open for reading",()=>{
 for(const [path,open] of verdicts as [string,boolean][])expect([path,lostPathVerdictV1(path,policy,false,true)===null]).toEqual([path,open]);
});

test("read and listing answer inside the named folder and refuse beside it",()=>{
 const root=build();
 expect((lostReadV1(root,read.paths,policy).rows as readonly {error?:string}[]).map(row=>row.error??null)).toEqual(read.errors);
 expect((lostListV1(root,listing.dirs,policy).rows as readonly {error?:string}[]).map(row=>row.error??null)).toEqual(listing.errors);
});

test("a path that may be read may still not be moved",()=>{
 const root=build();
 expect(lostPathVerdictV1(sweep,policy)).toBe("protected");
 expect(existsSync(join(root,...sweep.split("/")))).toBe(true);
});

test("the shipped policy names exactly the three folders of one machine",()=>{
 expect((meshPolicyV1.lost as {readable:string[]}).readable).toEqual([".cache/live-tree",".cache/native-mcp",".cache/fleet-view-tests"]);
});
