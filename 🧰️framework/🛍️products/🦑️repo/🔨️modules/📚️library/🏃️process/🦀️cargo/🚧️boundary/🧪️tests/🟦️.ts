import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {admitCargoBoundaryEarlyV1,cargoBoundaryKindsV1,cargoSelectedPackageNamesV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-boundary-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const crate=(directory:string,boundary:string)=>write(directory,"c/Cargo.toml",`[package]\nname="c"\nversion="0.1.0"\nedition="2021"\n[package.metadata.semio.rust-source-boundary]\n${boundary}`);
const refusal=async(directory:string,args:string[]):Promise<{key:string;values:Record<string,unknown>}|undefined>=>{try{await admitCargoBoundaryEarlyV1(directory,args,join(directory,"c"),{enforcement:"refuse"});return undefined;}catch(error){return error as {key:string;values:Record<string,unknown>};}};

test("package and entry selection read Cargo's own flag spellings",()=>{
 expect(cargoSelectedPackageNamesV1(["check","-p","a","--package","b","--package=c","-pd","--","-p","e"])).toEqual(["a","b","c","d"]);
 expect(cargoBoundaryKindsV1(["check"])).toEqual(["lib","bin","build"]);
 expect(cargoBoundaryKindsV1(["test"])).toEqual(["lib","bin","build","lib-test","test"]);
 expect(cargoBoundaryKindsV1(["check","--all-targets"])).toEqual(["lib","bin","build","lib-test","test","example","bench"]);
});

test("authored Rust over the boundary is refused before the compiler with the admission's own refusal",scratch(async directory=>{
 crate(directory,"maxSourceBytes=1500\nmaxSourceFiles=4\nmaxActiveLines=1000\n");
 write(directory,"c/src/lib.rs","// "+"x".repeat(1600)+"\npub const A:u8=1;\n");
 const size=statSync(join(directory,"c/src/lib.rs")).size,found=await refusal(directory,["check"]);
 expect(found).toMatchObject({key:"process.source.boundary-exceeded",values:{crate:"c",files:1,maxFiles:4,bytes:size,maxBytes:1500}});
 expect(await refusal(directory,["fmt"])).toBeUndefined();
}));

test("files embedded by include_str! and include_bytes! are data: they do not count against the boundary",scratch(async directory=>{
 crate(directory,"maxSourceBytes=1500\nmaxSourceFiles=2\nmaxActiveLines=1000\n");
 write(directory,"c/src/lib.rs",'pub const A:&str=include_str!("../data/a.json");\npub const B:&[u8]=include_bytes!("../data/b.bin");\npub const C:&str=include_str!("../data/c.json");\n');
 for(const name of ["a.json","b.bin","c.json"])write(directory,"c/data/"+name,"y".repeat(200000));
 expect(await refusal(directory,["check"])).toBeUndefined();
 expect(await refusal(directory,["test"])).toBeUndefined();
}));

test("embedded data is bounded by its own closure ceiling",scratch(async directory=>{
 crate(directory,"maxSourceBytes=100000\nmaxSourceFiles=4\nmaxActiveLines=1000\n");
 const count=257;
 write(directory,"c/src/lib.rs",Array.from({length:count},(_,at)=>`pub const D${at}:&str=include_str!("../data/${at}.txt");`).join("\n")+"\n");
 for(let at=0;at<count;at++)write(directory,`c/data/${at}.txt`,"z");
 expect(await refusal(directory,["check"])).toMatchObject({key:"process.source.embedded-exceeded",values:{crate:"c",files:count,maxFiles:256,bytes:count,maxBytes:16777216}});
}));

test("a crate near its boundary warns once per count and still builds",scratch(async directory=>{
 crate(directory,"maxSourceBytes=2000\nmaxSourceFiles=4\nmaxActiveLines=1000\n");
 write(directory,"c/src/lib.rs","// "+"x".repeat(1900)+"\npub const A:u8=1;\n");
 const lines:string[]=[];
 await admitCargoBoundaryEarlyV1(directory,["check"],join(directory,"c"),{warn:line=>lines.push(line),enforcement:"refuse"});
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain("Rust crate c uses");
 expect(lines[0]).toContain("bytes");
}));

test("under the report enforcement a crate over its boundary is described loudly in both languages with its counts and the command goes on",scratch(async directory=>{
 crate(directory,"maxSourceBytes=1500\nmaxSourceFiles=4\nmaxActiveLines=1000\n");
 write(directory,"c/src/lib.rs","// "+"x".repeat(1600)+"\npub const A:u8=1;\n");
 const lines:string[]=[],size=statSync(join(directory,"c/src/lib.rs")).size;
 await admitCargoBoundaryEarlyV1(directory,["check"],join(directory,"c"),{warn:line=>lines.push(line),enforcement:"report"});
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain("WARNING: Rust crate c is over its source boundary for `cargo check` (bytes)");
 expect(lines[0]).toContain(`${size} of 1500 bytes`);
 expect(lines[0]).toContain("WARNUNG: Rust-Crate c");
 expect(await refusal(directory,["check"])).toMatchObject({key:"process.source.boundary-exceeded"});
}));

test("a test target over the boundary is reported for test and check --tests and not for check, as the counted entries say",scratch(async directory=>{
 crate(directory,"maxSourceBytes=262144\nmaxSourceFiles=2\nmaxActiveLines=1000\n");
 write(directory,"c/src/lib.rs","pub fn a(){}\n");write(directory,"c/tests/t.rs","mod x;\nmod y;\n");write(directory,"c/tests/x.rs","");write(directory,"c/tests/y.rs","");
 expect(await refusal(directory,["check"])).toBeUndefined();
 for(const args of [["test"],["check","--tests"],["clippy","--all-targets"],["lint"]])expect(await refusal(directory,args),args.join(" ")).toMatchObject({key:"process.source.boundary-exceeded",values:{files:3,maxFiles:2}});
}));
