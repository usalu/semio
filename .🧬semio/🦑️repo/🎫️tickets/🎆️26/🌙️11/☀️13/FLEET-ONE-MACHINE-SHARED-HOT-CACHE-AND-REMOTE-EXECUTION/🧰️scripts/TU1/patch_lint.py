import re,sys
W='/Users/ueli/semio-wave-sp/1205/TU1/w/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/'
def sub(text,old,new,count=1):
    assert text.count(old)==count,(old[:80],text.count(old))
    return text.replace(old,new)
p=W+L+'🦀️crates/🟦️.ts'
t=open(p,encoding='utf8').read()
t=sub(t,'import {dirname,join,relative,resolve,sep} from "node:path";','import {basename,dirname,join,relative,resolve,sep} from "node:path";')
t=sub(t,'export type LimitsEntryV1=Readonly<{kind:"lib"|"bin"|"build"|"lib-test"|"test"|"example"|"bench";path:string}>;',
'export type LimitsEntryV1=Readonly<{kind:"lib"|"bin"|"build"|"lib-test"|"test"|"example"|"bench";path:string;target:string}>;')
t=sub(t,"the package, its entries, the boundary that applies (the repository boundary tightened by the crate's own `rust-source-boundary`), the default features",
"the package, its entries, the crate's own `rust-source-boundary` table (the boundary of every unit is resolved from it per entry), the default features")
t=sub(t,'entries:readonly LimitsEntryV1[];boundary:CargoSourceBoundaryPolicyV1;features','entries:readonly LimitsEntryV1[];own:unknown;features')
old_types=t[t.index('/** 📏️ The largest closure of a crate'):t.index('/** 🔌️ The seams of the crate measurement')]
new_types='''/** 📏️ One axis of a unit: the largest count, the entry and cfg set that reach it, and for lines the files read with the largest ones, for bytes the largest files. */
export type LimitsAxisPeakV1=Readonly<{value:number;entry:string;set:string;count?:number;largest?:string}>;
/** 🧱️ The three counted axes of a source closure, named as the gate's excess names them. */
export type LimitsAxisV1="files"|"bytes"|"lines";
/** 🎯️ One compiler unit of a crate with the boundary the build admission resolves for it (a declared row of its library or binary, the repository boundary otherwise, tightened by the crate's own table) and its largest count per axis. */
export type LimitsUnitClosureV1=Readonly<{kind:string;target:string;boundary:CargoSourceBoundaryPolicyV1;peaks:Readonly<Record<LimitsAxisV1,LimitsAxisPeakV1>>}>;
/** 📏️ The largest closure of a crate: its active lines, the entry and cfg set that reach them, the source files with theirs (largest first), every file any entry reads under any set and the closure of every unit against its own boundary. */
export type LimitsClosureV1=Readonly<{lines:number;entry:string;set:string;files:readonly Readonly<{path:string;lines:number}>[];members:ReadonlySet<string>;units:readonly LimitsUnitClosureV1[]}>;
'''
t=t.replace(old_types,new_types)
t=sub(t,'''/** 🛡️ The boundary the gate applies to a crate: the repository boundary of the caching policy, tightened by the crate's own table, through the gate's own resolver. */
export const limitsBoundaryV1=(own:unknown):CargoSourceBoundaryPolicyV1=>effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1,typeof own==="object"&&own!==null?own as CargoSourceBoundaryPolicyV1:null as never);''',
'''/** 🛡️ The boundary the gate applies to a unit: the repository boundary of the caching policy with the authored row of the unit's library or binary (a test unit takes the row of the unit it tests), tightened by the crate's own table, through the gate's own resolver. */
export const limitsBoundaryV1=(own:unknown,unit?:Parameters<typeof effectiveCargoSourceBoundaryV1>[2]):CargoSourceBoundaryPolicyV1=>effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1,typeof own==="object"&&own!==null?own as CargoSourceBoundaryPolicyV1:null as never,unit);

const unitKinds={lib:"library",bin:"binary",example:"binary","lib-test":"test",test:"test",bench:"test",build:"build-script"} as const;
/** 🧾️ The compiler unit an entry builds, named as the build admission names it: the manifest, the package, the target and the compiler kind (a library test harness, an integration test and a bench are `test`, an example is `binary`). */
export const limitsUnitOfV1=(crate:LimitsCrateV1,entry:LimitsEntryV1):Readonly<{manifest:string;packageName:string;target:string;kind:string}>=>({manifest:crate.manifest,packageName:crate.name,target:entry.target,kind:unitKinds[entry.kind]});''')
t=sub(t,'add=(kind:LimitsEntryV1["kind"],path:string):void=>{if(existsSync(path)&&!entries.some(entry=>entry.path===path))entries.push({kind,path});};',
'add=(kind:LimitsEntryV1["kind"],path:string,target:string):void=>{if(existsSync(path)&&!entries.some(entry=>entry.path===path))entries.push({kind,path,target});};')
t=sub(t,' add("lib",at(typeof lib.path==="string"?lib.path:rules.libraryPath));',
' add("lib",at(typeof lib.path==="string"?lib.path:rules.libraryPath),(typeof lib.name==="string"?lib.name:name).replace(/-/gu,"_"));')
t=sub(t,'if(typeof one.path==="string")add("bin",at(one.path));}','if(typeof one.path==="string")add("bin",at(one.path),typeof one.name==="string"?one.name:basename(one.path,".rs"));}')
t=sub(t,' add("bin",at(rules.binaryPath));',' add("bin",at(rules.binaryPath),name);')
t=sub(t,' add("build",at(typeof pkg.build==="string"?pkg.build:rules.buildPath));',' add("build",at(typeof pkg.build==="string"?pkg.build:rules.buildPath),"build-script-build");')
t=sub(t,'if(library!==undefined)entries.push({kind:"lib-test",path:library.path});','if(library!==undefined)entries.push({kind:"lib-test",path:library.path,target:library.target});')
t=sub(t,'if(typeof one.path==="string")add(kind,at(one.path));}','if(typeof one.path==="string")add(kind,at(one.path),typeof one.name==="string"?one.name:basename(one.path,".rs"));}')
t=sub(t,'if(entry.isFile()&&entry.name.endsWith(".rs"))add(kind,join(folder,entry.name));','if(entry.isFile()&&entry.name.endsWith(".rs"))add(kind,join(folder,entry.name),entry.name.slice(0,-3));')
t=sub(t,'else if(entry.isDirectory())add(kind,join(folder,entry.name,"main.rs"));','else if(entry.isDirectory())add(kind,join(folder,entry.name,"main.rs"),entry.name);')
t=sub(t,'return {name,manifest,entries,boundary:limitsBoundaryV1(semio["rust-source-boundary"]),features','return {name,manifest,entries,own:semio["rust-source-boundary"],features')
t=sub(t,'boundary, default features and the number of declared dependencies','own boundary table, default features and the number of declared dependencies')
i=t.index('/** 🔢️ The largest closure of a crate')
j=t.index('/** 🚦️ Compares the largest measured count')
new_measure='''const topOf=(inputs:readonly Readonly<{path:string;bytes:number;activeLines:number}>[],axis:"bytes"|"activeLines",root:string):string=>inputs.map(input=>({path:posix(relative(root,resolve(root,input.path))),value:input[axis]}))
 .sort((a,b)=>b.value-a.value||(a.path<b.path?-1:1)).slice(0,rules.largestFiles).map(file=>`${file.path} (${file.value})`).join(", ");

/** 🔢️ The largest closure of a crate: every entry (test, example and bench targets and the library test harness with cfg `test`, the others under host and wasm32) read by the compiler admission's own source closure (`readRustSourceClosureV1`, the counter of the gate, `activeLines` per file summed), the maximum kept per crate and, per compiler unit, per axis against the boundary the build admission resolves for that unit. Undefined when the crate has no entry or none of its entries can be read (the gate names such a crate itself). */
export async function limitsMeasureCrateV1(root:string,crate:LimitsCrateV1,ports:LimitsCratePortsV1={}):Promise<LimitsClosureV1|undefined>{
 const read=async(path:string)=>{
  ports.signal?.throwIfAborted();
  return ports.read?ports.read(path):readLimitsFileV1(root,posix(relative(root,path)),policy.limits.maximumFileBytes);
 },manifestDirectory=resolve(root,dirname(crate.manifest));
 let best:Omit<LimitsClosureV1,"members"|"units">|undefined;const members=new Set<string>();
 const empty:LimitsAxisPeakV1={value:0,entry:"",set:""},units=new Map<string,{kind:string;target:string;boundary:CargoSourceBoundaryPolicyV1;peaks:Record<LimitsAxisV1,LimitsAxisPeakV1>}>();
 const sets=limitsCfgSetsV1(crate.features,ports.platform,ports.architecture);
 for(const entry of crate.entries.slice(0,rules.maximumEntries))for(const set of entry.kind==="lib"||entry.kind==="bin"||entry.kind==="build"?sets:sets.slice(0,1).map(set=>({name:set.name,cfg:[...set.cfg,"test"]}))){
  ports.signal?.throwIfAborted();
  let inputs;try{inputs=await readRustSourceClosureV1([entry.path],resolve(root),set.cfg,read,{manifestDirectory,generated:()=>undefined,compilerGenerated:()=>undefined});}catch{ports.signal?.throwIfAborted();continue;}
  const lines=inputs.reduce((sum,input)=>sum+input.activeLines,0);
  const label=posix(relative(root,entry.path))+(entry.kind==="lib-test"?" (test)":"");
  const counts:Record<LimitsAxisV1,number>={lines,files:inputs.length,bytes:inputs.reduce((sum,input)=>sum+input.bytes,0)};
  const identity=limitsUnitOfV1(crate,entry),key=identity.kind+"|"+identity.target;
  const unit=units.get(key)??{kind:identity.kind,target:identity.target,boundary:limitsBoundaryV1(crate.own,identity),peaks:{lines:empty,files:empty,bytes:empty}};
  units.set(key,unit);
  for(const axis of ["lines","files","bytes"] as const){
   if(counts[axis]<=unit.peaks[axis].value)continue;
   unit.peaks[axis]={value:counts[axis],entry:label,set:set.name,...axis==="lines"?{count:inputs.length,largest:topOf(inputs,"activeLines",root)}:axis==="bytes"?{largest:topOf(inputs,"bytes",root)}:{}};
  }
  for(const input of inputs)members.add(posix(relative(root,resolve(root,input.path))));
  if(best===undefined||lines>best.lines)best={lines,entry:label,set:set.name,files:inputs.map(input=>({path:posix(relative(root,resolve(root,input.path))),lines:input.activeLines})).sort((a,b)=>b.lines-a.lines||(a.path<b.path?-1:1))};
 }
 return best===undefined?undefined:{...best,members,units:[...units.values()]};
}

'''
t=t[:i]+new_measure+t[j:]
k=t.index('/** 🚦️ Compares the largest measured count')
t=t[:k]+'''/** 🚦️ The unit of a closure closest to its own limit on one axis (the largest share of that unit's boundary, the first on a tie), with the limit it is read against and whether the gate's own comparison refuses it. */
export function limitsWorstUnitV1(closure:LimitsClosureV1,axis:LimitsAxisV1):Readonly<{unit:LimitsUnitClosureV1;peak:LimitsAxisPeakV1;limit:number;over:boolean}>|undefined{
 const maximum={files:"maxSourceFiles",bytes:"maxSourceBytes",lines:"maxActiveLines"} as const;
 let worst:{unit:LimitsUnitClosureV1;peak:LimitsAxisPeakV1;limit:number}|undefined;
 for(const unit of closure.units){
  const peak=unit.peaks[axis],limit=unit.boundary[maximum[axis]];
  if(worst===undefined||peak.value*worst.limit>worst.peak.value*limit)worst={unit,peak,limit};
 }
 return worst===undefined?undefined:{...worst,over:cargoSourceBoundaryExcessV1(worst.unit.boundary,{files:worst.unit.peaks.files.value,bytes:worst.unit.peaks.bytes.value,lines:worst.unit.peaks.lines.value}).includes(axis)};
}
'''
open(p,'w',encoding='utf8').write(t)

p=W+L+'🟦️.ts'
t=open(p,encoding='utf8').read()
t=sub(t,'import {limitsCratesOfV1,limitsExcessV1,limitsMeasureCrateV1,limitsReadCrateV1,','import {limitsCratesOfV1,limitsMeasureCrateV1,limitsReadCrateV1,limitsWorstUnitV1,')
i=t.index('   const excess=limitsExcessV1(crate,closure)')
j=t.index('  const name=crate.name.replace(/-/gu,"_"),predictions')
new='''   for(const axis of ["files","bytes"] as const){
    const unit=limitsWorstUnitV1(closure,axis);if(unit===undefined)continue;
    const status=unit.over?"over":limitsStatusV1(unit.peak.value,unit.limit,limits.warnBasisPoints.crate);
    if(status!=="ok")extra.push({kind:`source-${axis}`,subject:crate.name,value:unit.peak.value,limit:unit.limit,basisPoints:share(unit.peak.value,unit.limit),status,detail:{unit:unit.peak.entry,set:unit.peak.set,...unit.peak.largest===undefined?{}:{largest:unit.peak.largest}}});
   }
   const active=limitsWorstUnitV1(closure,"lines");
   if(active!==undefined){
    const status=active.over?"over":limitsStatusV1(active.peak.value,active.limit,limits.warnBasisPoints.crate);
    if(status!=="ok")extra.push({kind:"crate",subject:crate.name,value:active.peak.value,limit:active.limit,basisPoints:share(active.peak.value,active.limit),status,detail:{unit:active.peak.entry,set:active.peak.set,files:active.peak.count??0,largest:active.peak.largest??""}});
   }
'''
t=t[:i]+new+t[j:]
open(p,'w',encoding='utf8').write(t)
print('ok')

p=W+L+'🦀️crates/🟦️.ts'
t=open(p,encoding='utf8').read()
t=sub(t,'platform?:string;architecture?:string;signal?:AbortSignal;','platform?:string;architecture?:string;policy?:CargoSourceBoundaryPolicyV1;signal?:AbortSignal;')
t=sub(t,'export const limitsBoundaryV1=(own:unknown,unit?:Parameters<typeof effectiveCargoSourceBoundaryV1>[2]):CargoSourceBoundaryPolicyV1=>effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1,',
 'export const limitsBoundaryV1=(own:unknown,unit?:Parameters<typeof effectiveCargoSourceBoundaryV1>[2],authored:CargoSourceBoundaryPolicyV1=caching.storage.sourceBoundary as CargoSourceBoundaryPolicyV1):CargoSourceBoundaryPolicyV1=>effectiveCargoSourceBoundaryV1(authored,')
t=sub(t,'boundary:limitsBoundaryV1(crate.own,identity),peaks','boundary:limitsBoundaryV1(crate.own,identity,ports.policy),peaks')
t=sub(t,'🔌️ The seams of the crate measurement; tests replace them. */','🔌️ The seams of the crate measurement; tests replace them (`policy` is the authored boundary the units are resolved against, default the repository caching policy). */')
open(p,'w',encoding='utf8').write(t)
print('ok2')
