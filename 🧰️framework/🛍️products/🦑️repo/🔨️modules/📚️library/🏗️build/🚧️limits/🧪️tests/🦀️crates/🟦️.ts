import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {limitsBoundaryV1,limitsCfgSetsV1,limitsCratesOfV1,limitsDefaultFeaturesV1,limitsMeasureCrateV1,limitsReadCrateV1} from "../../🦀️crates/🟦️.ts";
import {limitsFormatV1,limitsRunV1,validateLimitsReportV1,type LimitsMeasureRowV1} from "../../🟦️.ts";
import {runLimitsCliV1} from "../../⌨️command/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-crates-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const body=(lines:number,prefix="x")=>Array.from({length:lines},(_,at)=>`pub const ${prefix}${at}:u8=1;`).join("\n")+"\n";
const manifest=(name:string,extra="")=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${extra}`;
const rows=(report:{rows:readonly unknown[]},kind:string):readonly LimitsMeasureRowV1[]=>(report.rows as readonly LimitsMeasureRowV1[]).filter(row=>row.kind===kind);
const oracle=(root:string,entry:string,cfg:readonly string[])=>{
 write(root,"case.json",JSON.stringify({root,entry:join(root,entry),cfg}));
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(root,"case.json")],{encoding:"utf8"});
 expect(result.status).toBe(0);
 return JSON.parse(result.stdout) as {files:string[];lines:number};
};

const print=(args:string[])=>spawnSync("rustc",["--print","cfg",...args],{encoding:"utf8"}),rustc=print(["--target","wasm32-wasip2"]).status===0&&print(["--target","wasm32-unknown-unknown"]).status===0&&print([]).status===0;

test.skipIf(!rustc)("the cfg sets agree with rustc for the running platform, for wasm32 and for the browser (oracle: rustc --print cfg)",()=>{
 const host=print([]),wasm=print(["--target","wasm32-wasip2"]);
 const keys=["panic","target_arch","target_os","target_family","target_endian","target_pointer_width"],bare=["unix","windows"];
 const unquote=(text:string):string[]=>text.split("\n").filter(line=>keys.some(key=>line.startsWith(key+"="))||bare.includes(line)).map(line=>line.replace(/=(".*")$/u,(_,quoted)=>"="+JSON.parse(quoted))).sort();
 const [hostSet,wasmSet,browserSet]=limitsCfgSetsV1([]),browser=print(["--target","wasm32-unknown-unknown"]);
 const mine=(set:readonly string[])=>[...set].filter(value=>keys.some(key=>value.startsWith(key+"="))||bare.includes(value)).sort();
 expect(hostSet!.name).toBe("host");expect(wasmSet!.name).toBe("wasm32");
 expect(mine(hostSet!.cfg)).toEqual(unquote(host.stdout));
 expect(mine(wasmSet!.cfg)).toEqual(unquote(wasm.stdout));
 expect(browserSet!.name).toBe("browser");
 expect(mine(browserSet!.cfg)).toEqual(unquote(browser.stdout));
});

test("default features are the ones the default list enables by name, nothing from dependencies",()=>{
 expect(limitsDefaultFeaturesV1({default:["a","dep:x","y/z"],a:["b"],b:[],c:[]})).toEqual(["a","b"]);
 expect(limitsDefaultFeaturesV1({})).toEqual([]);
 expect(limitsCfgSetsV1(["a"],"darwin","arm64")[0]!.cfg).toContain("feature=a");
});

test("the boundary of a crate is the repository boundary tightened by its own table, through the gate's resolver",scratch(directory=>{
 expect(limitsBoundaryV1(undefined).maxActiveLines).toBe(4000);
 expect(limitsBoundaryV1({version:1,maxSourceBytes:100,maxSourceFiles:3,maxActiveLines:50})).toEqual({version:1,maxSourceBytes:100,maxSourceFiles:3,maxActiveLines:50});
 expect(limitsBoundaryV1({version:1,maxSourceBytes:9e9,maxSourceFiles:999,maxActiveLines:9000}).maxActiveLines).toBe(4000);
 write(directory,"a/Cargo.toml",manifest("tight",'\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=1000\n\n[features]\ndefault=["x"]\nx=[]\n\n[dependencies]\nfoo="1"\n\n[build-dependencies]\nbar="1"\n'));
 write(directory,"a/src/lib.rs","pub fn a(){}\n");
 const crate=limitsReadCrateV1(directory,"a/Cargo.toml")!;
 expect([crate.name,crate.boundary.maxActiveLines,crate.features,crate.dependencies,crate.entries.map(entry=>entry.kind)]).toEqual(["tight",1000,["x"],2,["lib","lib-test"]]);
 expect(limitsReadCrateV1(directory,"missing/Cargo.toml")).toBeUndefined();
 write(directory,"w/Cargo.toml","[workspace]\nmembers=[]\n");expect(limitsReadCrateV1(directory,"w/Cargo.toml")).toBeUndefined();
}));

test("a module compiled only for the browser counts, one compiled only for the component counts too",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("web"));
 write(directory,"c/src/lib.rs",'#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]\nmod session;\n#[cfg(all(target_arch = "wasm32", target_env = "p2"))]\nmod component;\n');
 write(directory,"c/src/session.rs","pub fn s() {}\n".repeat(40));write(directory,"c/src/component.rs","pub fn c() {}\n".repeat(20));
 const closure=await limitsMeasureCrateV1(directory,limitsReadCrateV1(directory,"c/Cargo.toml")!);
 expect([...closure!.members].sort()).toEqual(["c/src/component.rs","c/src/lib.rs","c/src/session.rs"]);
 expect(closure!.set).toBe("browser");expect(closure!.files.map(file=>file.path)).toContain("c/src/session.rs");
}));

test("the closure lines equal an independent walk of the mod tree, mounts and nested modules included, and the files follow the cfg",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("walk"));
 write(directory,"c/src/lib.rs",`mod a;\n#[path = "p/q.rs"]\nmod q;\n#[cfg(target_os = "linux")]\nmod only_linux;\n#[cfg(target_os = "macos")]\nmod only_mac;\n#[cfg(unix)]\nmod unix_only;\n${body(7,"l")}`);
 write(directory,"c/src/a.rs",`mod b;\n${body(5,"a")}`);write(directory,"c/src/a/b.rs",body(11,"b"));write(directory,"c/src/p/q.rs",body(3,"q"));
 write(directory,"c/src/only_linux.rs",body(13,"x"));write(directory,"c/src/only_mac.rs",body(17,"y"));write(directory,"c/src/unix_only.rs",body(19,"z"));
 const crate=limitsReadCrateV1(directory,"c/Cargo.toml")!;
 for(const [platform,architecture,extra] of [["darwin","arm64","only_mac.rs"],["linux","x64","only_linux.rs"]] as const){
  const set=limitsCfgSetsV1([],platform,architecture)[0]!,expected=oracle(directory,"c/src/lib.rs",set.cfg),closure=await limitsMeasureCrateV1(directory,crate,{platform,architecture});
  expect(expected.files).toContain("c/src/"+extra);expect(expected.files).not.toContain("c/src/"+(extra==="only_mac.rs"?"only_linux.rs":"only_mac.rs"));
  expect([...closure!.members].filter(path=>path.endsWith(".rs")).sort()).toEqual(expected.files.filter(path=>!path.endsWith("case.json")));
 }
 const plain=limitsReadCrateV1(directory,"c/Cargo.toml")!,flat=mkdtempSync(join(tmpdir(),"semio-flat-"));
 try{
  write(flat,"c/Cargo.toml",manifest("flat"));write(flat,"c/src/lib.rs",`mod a;\n#[path = "p/q.rs"]\nmod q;\n${body(7,"l")}`);write(flat,"c/src/a.rs",`mod b;\n${body(5,"a")}`);write(flat,"c/src/a/b.rs",body(11,"b"));write(flat,"c/src/p/q.rs",body(3,"q"));
  const crate=limitsReadCrateV1(flat,"c/Cargo.toml")!,closure=await limitsMeasureCrateV1(flat,crate),expected=oracle(flat,"c/src/lib.rs",limitsCfgSetsV1([])[0]!.cfg);
  expect(closure!.lines).toBe(expected.lines);expect(closure!.files.map(file=>file.path).sort()).toEqual(expected.files.filter(path=>path!=="case.json").sort());expect(plain.name).toBe("walk");
 }finally{rmSync(flat,{recursive:true,force:true});}
}));

test("test, example and bench targets and the library's own test harness are measured, with cfg test, and a heavy test target warns its crate",scratch(async directory=>{
 write(directory,"t/Cargo.toml",manifest("targets",'\n[[test]]\nname="declared"\npath="checks/declared.rs"\n\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=100\n'));
 write(directory,"t/src/lib.rs",`pub fn a(){}\n#[cfg(test)]\nmod unit;\n`);write(directory,"t/src/unit.rs",body(60));
 write(directory,"t/tests/found.rs",body(10));write(directory,"t/tests/dir/main.rs",body(5));write(directory,"t/checks/declared.rs",body(95));write(directory,"t/examples/e.rs",body(3));write(directory,"t/benches/b.rs",body(4));
 const crate=limitsReadCrateV1(directory,"t/Cargo.toml")!;
 expect(crate.entries.map(entry=>[entry.kind,entry.path.slice(directory.length+1)])).toEqual([["lib","t/src/lib.rs"],["lib-test","t/src/lib.rs"],["test","t/checks/declared.rs"],["test","t/tests/dir/main.rs"],["test","t/tests/found.rs"],["example","t/examples/e.rs"],["bench","t/benches/b.rs"]]);
 const closure=await limitsMeasureCrateV1(directory,crate);
 expect(closure!.entry).toBe("t/checks/declared.rs");expect(closure!.lines).toBe(96);
 write(directory,"t/checks/declared.rs",body(10));
 const test=await limitsMeasureCrateV1(directory,crate);
 expect([test!.entry,test!.lines]).toEqual(["t/src/lib.rs (test)",65]);
 write(directory,"t/checks/declared.rs",body(85));
 const report=await limitsRunV1(directory,["t/tests/found.rs"],{peaks:new Map(),telemetry:join(directory,"none")});
 expect(rows(report,"crate").map(row=>[row.status,row.value,row.detail!.unit])).toEqual([["near",86,"t/checks/declared.rs"]]);
}));

test("a crate warns near at 80 percent of its boundary and is over above it, by the gate's own comparison",scratch(async directory=>{
 const run=async(active:number)=>{write(directory,"c/src/lib.rs",body(active-1));return limitsRunV1(directory,["c/src/lib.rs"],{peaks:new Map(),telemetry:join(directory,"none")});};
 write(directory,"c/Cargo.toml",manifest("edge",'\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=100\n'));
 const seen:[number,string[]][]=[];
 for(const lines of [78,79,80,98,99,100]){const report=await run(lines);seen.push([lines,rows(report,"crate").map(row=>row.status)]);expect(validateLimitsReportV1(report)).toEqual([]);}
 expect(seen).toEqual([[78,[]],[79,[]],[80,["near"]],[98,["near"]],[99,["near"]],[100,["near"]]]);
 const over=await run(101),row=rows(over,"crate")[0]!;
 expect([row.status,row.value,row.limit,row.basisPoints,over.counts]).toEqual(["over",101,100,10100,{near:0,over:1}]);
 expect(row.detail!.largest).toContain("c/src/lib.rs (101)");
}));

test("a crate in the layout of this repository is found from the file it owns, a file its closure does not read warns nothing, and a changed manifest or folder measures its crate",scratch(async directory=>{
 write(directory,"x/Cargo.toml","[workspace]\n");
 write(directory,"x/📦️packages/🦀️rust/Cargo.toml",manifest("laid",'\n[lib]\npath="../../🦀️.rs"\n\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=40\n'));
 write(directory,"x/🦀️.rs",`#[path = "m/🦀️.rs"]\nmod m;\n${body(10)}`);write(directory,"x/m/🦀️.rs",body(35,"m"));write(directory,"x/orphan/🦀️.rs",body(500,"o"));
 const run=(paths:string[])=>limitsRunV1(directory,paths,{peaks:new Map(),telemetry:join(directory,"none")});
 expect(limitsCratesOfV1(directory,"x/m/🦀️.rs").map(crate=>crate.name)).toEqual(["laid"]);
 for(const path of ["x/m/🦀️.rs","x/🦀️.rs","x","x/📦️packages/🦀️rust/Cargo.toml","x/📦️packages/🦀️rust"]){const report=await run([path]);expect(rows(report,"crate").map(row=>[row.subject,row.status,row.value]),path).toEqual([["laid","over",49]]);}
 expect(rows(await run(["x/orphan/🦀️.rs"]),"crate")).toEqual([]);
 expect(rows(await run(["x/readme.md"]),"crate")).toEqual([]);
}));

test("a check reads only the manifests above or below what changed and only the files its crates read (no walk of the checkout)",scratch(async directory=>{
 for(let at=0;at<40;at++){write(directory,`other/c${at}/Cargo.toml`,manifest("other"+at));write(directory,`other/c${at}/src/lib.rs`,body(4));}
 write(directory,"mine/Cargo.toml",manifest("mine"));write(directory,"mine/src/lib.rs",`mod a;\n${body(3)}`);write(directory,"mine/src/a.rs",body(3));
 const parsed:string[]=[],reads:string[]=[];
 await limitsRunV1(directory,["mine/src/a.rs"],{peaks:new Map(),telemetry:join(directory,"none"),toml:text=>{parsed.push(text);return (globalThis as unknown as {Bun:{TOML:{parse:(text:string)=>unknown}}}).Bun.TOML.parse(text);},read:async path=>{reads.push(path);return new Uint8Array(await readFile(path));}});
 expect(parsed.length).toBeLessThanOrEqual(2);
 expect(reads.every(path=>path.includes("/mine/"))).toBe(true);expect(reads.length).toBeGreaterThan(0);
}));

test("the report prints a crate row in both languages and the command exits 1 for a crate over, and for a crate near with --strict",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("shown",'\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=100\n'));write(directory,"c/src/lib.rs",body(90));
 const out:string[]=[],run=(args:string[])=>{out.length=0;return runLimitsCliV1(directory,args,{SEMIO_LANGUAGE:"en"},line=>out.push(line),{directory,check:{peaks:new Map(),telemetry:join(directory,"none")}});};
 expect(await run(["c/src/lib.rs"])).toBe(0);expect(out.join("\n")).toContain("NEAR crate shown: 91 of 100 active lines (91 %");
 expect(await run(["c/src/lib.rs","--strict"])).toBe(1);
 write(directory,"c/src/lib.rs",body(120));expect(await run(["c/src/lib.rs"])).toBe(1);
 expect(await run(["c/src/lib.rs","--json"])).toBe(1);expect(validateLimitsReportV1(JSON.parse(out.at(-1)!))).toEqual([]);
 const report=await limitsRunV1(directory,["c/src/lib.rs"],{peaks:new Map(),telemetry:join(directory,"none")});
 expect(limitsFormatV1(report,"de")[1]).toContain("Crate shown: 121 von 100 aktiven Zeilen");expect(limitsFormatV1(report,"de")[1]).not.toContain("active lines");
 expect([policy.warnBasisPoints.crate,policy.predict.ceilingMegabytes]).toEqual([8000,2048]);
}));

test("physical source limits report the worst targets independently of active lines",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("physical",`
[[test]]
name="file-count"
path="checks/file-count.rs"
[[test]]
name="byte-count"
path="checks/byte-count.rs"
[package.metadata.semio.rust-source-boundary]
maxSourceBytes=1500
maxSourceFiles=2
maxActiveLines=1000
`));
 write(directory,"c/src/lib.rs",body(40));
 write(directory,"c/checks/file-count.rs","mod a;\nmod b;\n");
 write(directory,"c/checks/a.rs","");
 write(directory,"c/checks/b.rs","");
 write(directory,"c/checks/byte-count.rs","// "+"ü".repeat(900)+"\n");
 const cfg=limitsCfgSetsV1([])[0]!.cfg;
 const byBytes=oracle(directory,"c/checks/byte-count.rs",[...cfg,"test"]).files;
 const byteCount=(await Promise.all(byBytes.map(file=>readFile(join(directory,file))))).reduce((count,file)=>count+file.byteLength,0);
 const fileCount=oracle(directory,"c/checks/file-count.rs",[...cfg,"test"]).files.length;
 const report=await limitsRunV1(directory,["c"],{peaks:new Map(),telemetry:join(directory,"none")});
 expect(validateLimitsReportV1(report)).toEqual([]);
 expect(rows(report,"crate")).toEqual([]);
 expect(rows(report,"source-bytes")).toMatchObject([{value:byteCount,limit:1500,status:"over",detail:{unit:"c/checks/byte-count.rs",set:"host",largest:`c/checks/byte-count.rs (${byteCount})`}}]);
 expect(rows(report,"source-files")).toMatchObject([{value:fileCount,limit:2,status:"over",detail:{unit:"c/checks/file-count.rs",set:"host"}}]);
 expect(limitsFormatV1(report,"en").join("\n")).toContain("physical source bytes");
 expect(limitsFormatV1(report,"de").join("\n")).toContain("Quelldateien");
}));
