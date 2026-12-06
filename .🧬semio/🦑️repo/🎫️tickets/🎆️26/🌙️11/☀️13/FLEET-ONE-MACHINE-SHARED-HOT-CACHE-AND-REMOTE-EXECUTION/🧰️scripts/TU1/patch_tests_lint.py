W='/Users/ueli/semio-wave-sp/1205/TU1/w/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/'
def sub(text,old,new):
    assert text.count(old)==1,old[:80]
    return text.replace(old,new)
p=W+L+'🧪️tests/🦀️crates/🟦️.ts'
t=open(p,encoding='utf8').read()
t=sub(t,'expect([crate.name,crate.boundary.maxActiveLines,crate.features','expect([crate.name,limitsBoundaryV1(crate.own).maxActiveLines,crate.features')
t=sub(t,'import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";','import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";')
t=sub(t,'import {limitsBoundaryV1,limitsCfgSetsV1,limitsCratesOfV1,limitsDefaultFeaturesV1,limitsMeasureCrateV1,limitsReadCrateV1} from','import {limitsBoundaryV1,limitsCfgSetsV1,limitsCratesOfV1,limitsDefaultFeaturesV1,limitsMeasureCrateV1,limitsReadCrateV1,limitsUnitOfV1} from')
t+='''
const metadata=spawnSync("cargo",["--version"],{encoding:"utf8"}).status===0;

test.skipIf(!metadata)("the units of a crate are named as Cargo names its targets (oracle: cargo metadata) and as the build admission names their compiler kind",scratch(directory=>{
 write(directory,"p/Cargo.toml",manifest("my-pkg",'\\n[workspace]\\n\\n[[bin]]\\nname="my-tool"\\npath="src/tool.rs"\\n\\n[[test]]\\nname="declared"\\npath="checks/declared.rs"\\n'));
 write(directory,"p/src/lib.rs","pub fn a(){}\\n");write(directory,"p/src/tool.rs","fn main(){}\\n");write(directory,"p/src/main.rs","fn main(){}\\n");
 write(directory,"p/tests/found.rs","");write(directory,"p/tests/dir/main.rs","fn main(){}\\n");write(directory,"p/examples/e.rs","fn main(){}\\n");write(directory,"p/benches/b.rs","");write(directory,"p/checks/declared.rs","");
 const run=spawnSync("cargo",["metadata","--no-deps","--format-version","1","--offline","--manifest-path",join(directory,"p/Cargo.toml")],{encoding:"utf8"});
 expect(run.status).toBe(0);
 const cargo=new Map<string,string>((JSON.parse(run.stdout).packages[0].targets as {name:string;src_path:string}[]).map(target=>[realpathSync(target.src_path),target.name]));
 const crate=limitsReadCrateV1(directory,"p/Cargo.toml")!,ours=new Map(crate.entries.filter(entry=>entry.kind!=="build"&&entry.kind!=="lib-test").map(entry=>[realpathSync(entry.path),entry.target]));
 expect([...ours].sort()).toEqual([...cargo].sort());
 expect(crate.entries.find(entry=>entry.kind==="lib-test")!.target).toBe("my_pkg");
 expect(crate.entries.map(entry=>[entry.kind,limitsUnitOfV1(crate,entry).kind])).toEqual([["lib","library"],["bin","binary"],["bin","binary"],["lib-test","test"],["test","test"],["test","test"],["test","test"],["example","binary"],["bench","test"]]);
}));

test("a crate is measured per unit against the row the build admission resolves for it, not against the repository default",scratch(async directory=>{
 const authored={version:1 as const,maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000,unitLimits:[
  {manifest:"w/Cargo.toml",packageName:"wide",target:"wide",kind:"library" as const,maxSourceBytes:262144,maxSourceFiles:8,maxActiveLines:200},
  {manifest:"w/Cargo.toml",packageName:"wide",target:"tool",kind:"binary" as const,maxSourceBytes:262144,maxSourceFiles:2,maxActiveLines:50},
 ]};
 write(directory,"w/Cargo.toml",manifest("wide",'\\n[[bin]]\\nname="tool"\\npath="src/tool.rs"\\n'));
 write(directory,"w/src/lib.rs",body(170));write(directory,"w/src/tool.rs",body(10));write(directory,"w/src/main.rs",body(3));
 const crate=limitsReadCrateV1(directory,"w/Cargo.toml")!,closure=(await limitsMeasureCrateV1(directory,crate,{policy:authored}))!;
 expect(closure.units.filter(unit=>unit.kind!=="test").map(unit=>[unit.kind,unit.target,unit.boundary.maxActiveLines,unit.boundary.maxSourceFiles,unit.peaks.lines.value]).sort()).toEqual([["binary","tool",50,2,11],["binary","wide",4000,32,4],["library","wide",200,8,171]].sort());
 const report=await limitsRunV1(directory,["w/src/lib.rs"],{peaks:new Map(),telemetry:join(directory,"none"),policy:authored});
 expect(rows(report,"crate").map(row=>[row.subject,row.status,row.value,row.limit,row.detail!.unit])).toEqual([["wide","near",171,200,"w/src/lib.rs"]]);
 write(directory,"w/src/tool.rs",body(60));
 const over=await limitsRunV1(directory,["w/src/tool.rs"],{peaks:new Map(),telemetry:join(directory,"none"),policy:authored});
 expect(rows(over,"crate").map(row=>[row.status,row.value,row.limit,row.detail!.unit])).toEqual([["over",61,50,"w/src/tool.rs"]]);
 expect(over.counts.over).toBe(1);
}));

test("a crate that includes compiler-generated source is still measured by what its closure holds, a refused read does not hide it from the lint",scratch(async directory=>{
 const authored={version:1 as const,maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000,unitLimits:[{manifest:"g/Cargo.toml",packageName:"generated",target:"generated",kind:"library" as const,maxSourceBytes:262144,maxSourceFiles:8,maxActiveLines:100}]};
 write(directory,"g/Cargo.toml",manifest("generated"));
 write(directory,"g/src/lib.rs",`include!(concat!(env!("OUT_DIR"),"/out.rs"));\n${body(84)}`);
 const report=await limitsRunV1(directory,["g/src/lib.rs"],{peaks:new Map(),telemetry:join(directory,"none"),policy:authored});
 expect(rows(report,"crate").map(row=>[row.subject,row.status,row.limit])).toEqual([["generated","near",100]]);
}));
'''
open(p,'w',encoding='utf8').write(t)
print('ok')
