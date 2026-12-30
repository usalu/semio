import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/";
const fixture=JSON.parse(await readFile(resolve(base,"🧪️tests/workspace-arguments.json"),"utf8"));
const {runTestRustCliV1}=await import(resolve(base,"⌨️command/🟦️.ts"));
const packages=fixture.packages.map((row:any)=>({...row,id:row.package}));
const path=(part:any)=>part.binary+"::"+part.filters[0];

test("exact Rust selections run only in their declared Cargo workspace",async()=>{
 const db=new Database(":memory:");try{for(const subset of [[fixture.parts[1]],[fixture.parts[0],fixture.parts[2]],[...fixture.parts]]){
  const calls:string[][]=[],fingerprints:string[][]=[],seen:string[]=[],byName=new Map<string,any>(subset.map((part:any)=>[part.package,part]));
  const code=await runTestRustCliV1("/workspace",["--language=en",...subset.map(path)],{},()=>{}, {packages:async()=>packages,notice:()=>{},fingerprint:async(_r:string,_c:string,args:readonly string[])=>{fingerprints.push([...args]);return "fixture"},schedule:async(req:any)=>{await req.work({jobId:"fixture",signal:req.signal,progress:()=>{}});return {exit:"ok",shared:false}},run:async(args:readonly string[],_r:string,_e:unknown,_s:unknown,line:Function)=>{calls.push([...args]);for(let i=0;i<args.length;i++)if(args[i]==="-p"){const part=byName.get(args[++i]!);if(!part)throw Error("unknown package");seen.push(part.package);line(`     Running unittests src/lib.rs (target/debug/deps/${part.binary}-0123456789abcdef)`);line(`test ${part.filters[0]} ... ok`)}return 0}});
  expect(code).toBe(0);const expected=fixture.expected.filter((row:any)=>row.args.some((v:string)=>byName.has(v)));expect(calls).toEqual(expected.map((x:any)=>x.args));expect(new Set(seen)).toEqual(new Set(subset.map((x:any)=>x.package)));expect(fingerprints).toEqual(expected.map((x:any)=>x.args));
  for(const args of calls){const names=args.filter((v:string)=>byName.has(v));const rows=names.map((name:string)=>packages.find((p:any)=>p.package===name).workspace??"Cargo.toml");const query=db.query("select count(distinct value) n from json_each(?)").get(JSON.stringify(rows)) as {n:number};expect(query.n).toBe(1)}
 }}finally{db.close()}
});


test("nested source listing uses the matching manifest and exact test follows",async()=>{
 const calls:string[][]=[],nested={...packages[1],directory:"/workspace/nested-one"};
 const code=await runTestRustCliV1("/workspace",["--language=en","nested-one/src/lib.rs"],{},()=>{}, {packages:async()=>[nested],notice:()=>{},fingerprint:async()=>"fixture",schedule:async(req:any)=>{await req.work({jobId:"fixture",signal:req.signal,progress:()=>{}});return {exit:"ok",shared:false}},run:async(args:readonly string[],_r:string,_e:unknown,_s:unknown,line:Function)=>{calls.push([...args]);line("     Running unittests src/lib.rs (target/debug/deps/nested_one-0123456789abcdef)");line(args.includes("--list")?"tests::first: test":"test tests::first ... ok");return 0}});
 expect(code).toBe(0);expect(calls).toHaveLength(2);for(const args of calls){const index=args.indexOf("--manifest-path");expect(index).toBeGreaterThan(-1);expect(args[index+1]).toBe("framework/Cargo.toml")};expect(calls[0]).toContain("--list");expect(calls[1]).toContain("tests::first");
});

test("cancellation between workspaces prevents another Cargo child",async()=>{
 const controller=new AbortController(),calls:string[][]=[];
 const code=await runTestRustCliV1("/workspace",["--language=en",...fixture.parts.map(path)],{},()=>{}, {signal:controller.signal,packages:async()=>packages,notice:()=>{},fingerprint:async()=>"fixture",schedule:async(req:any)=>{try{await req.work({jobId:"fixture",signal:req.signal,progress:()=>{}})}catch{}return {exit:"cancelled",shared:false}},run:async(args:readonly string[])=>{calls.push([...args]);controller.abort();return 0}});
 expect(code).toBe(130);expect(calls).toHaveLength(1);
});
