"""🧺️ Applies the second round to graph-closures-2-stage (a copy of graph-closures-stage): unknown catalog entries are kept and named, only a well-formed owner-peaks file travels as a spill, a kept group no longer protects a new one at its place, and the group tests follow. Run once. Usage: python3 -I graph-closures-2-stage.py"""
import json,os
S=os.path.expanduser('~/.local/share/semio/graph-closures-2-stage/tree/')+'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/'
def edit(name,pairs):
    t=open(S+name,encoding='utf8').read()
    for a,b,*n in pairs:
        assert t.count(a)==(n[0] if n else 1),(name,a[:90],t.count(a));t=t.replace(a,b)
    open(S+name,'w',encoding='utf8').write(t)

edit('🧬️schema/🔣️.json',[
('wird nichts gelöscht; der Plan läuft weiter."','wird nichts gelöscht; der Plan läuft weiter. Beide von Hand löschen, um den Platz freizugeben.", "unknownEn": "Graph retirement catalog entry {entry} is not known and was kept. Nothing below it is deleted, and while it is there no closure leaf is retired.", "unknownDe": "Der Eintrag {entry} im Freigabe-Katalog des Graphen ist unbekannt und bleibt erhalten. Darunter wird nichts gelöscht, und solange er dort liegt, wird kein Abschlussblatt freigegeben.", "travelledSpillMaximumBytes": 1048576'),
('the plan goes on."','the plan goes on. Delete both by hand to free the space."'),
('"SetAside":','"TravelledPeaks": {"description": "EN: The one spill that travels with a retired group, the learned owner peaks of a graph writer (owner-peaks.json): samples in bytes per owner kind. A file of that name with another form is not one and stays, with its group. DE: Die eine Auslagerung, die mit einer freigegebenen Gruppe reist, die gelernten Spitzenwerte eines Graph-Schreibers (owner-peaks.json): Messwerte in Bytes je Art. Eine Datei dieses Namens in anderer Form ist keine und bleibt, mit ihrer Gruppe.", "type": "object", "additionalProperties": {"type": "array", "items": {"type": "number", "minimum": 0}}},\n    "SetAside":')])

edit('🪟️policy/🟦️.ts',[
('const SET_ASIDE=schema.definitions.SetAside.const;\n','''const SET_ASIDE=schema.definitions.SetAside.const;
/** 🧳️ Whether the bytes are the learned owner peaks (`TravelledPeaks`) within the size bound, the only spill that travels with a retired group. */
export function travelledPeaksV1(bytes:Uint8Array):boolean{
 if(bytes.length>SET_ASIDE.travelledSpillMaximumBytes)return false;
 try{return validateJsonSchemaSubset(schema.definitions.TravelledPeaks,JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)),schema).length===0;}catch{return false;}
}
/** 📣️ The report of one unknown catalog entry that was kept, in English and German. */
export function buildGraphRetirementUnknownTextV1(entry:string):string{return SET_ASIDE.unknownEn.replace("{entry}",entry)+" / "+SET_ASIDE.unknownDe.replace("{entry}",entry);}
''')])
if 'validateJsonSchemaSubset' not in open(S+'🪟️policy/🟦️.ts',encoding='utf8').read().split('const SET_ASIDE')[0]:
    head=open(S+'🟦️.ts',encoding='utf8').read().split('\n');line=next(l for l in head if l.startswith('import{validateJsonSchemaSubset}'))
    p=open(S+'🪟️policy/🟦️.ts',encoding='utf8').read().split('\n');at=next(i for i,l in enumerate(p) if l.startswith('import'))
    p.insert(at,line.replace('from "','from "../').replace('from "../../','from "../../'));open(S+'🪟️policy/🟦️.ts','w',encoding='utf8').write('\n'.join(p))

edit('🟦️.ts',[
('buildGraphRetirementAsideTextV1}from"./🪟️policy/🟦️.ts";','buildGraphRetirementAsideTextV1,buildGraphRetirementUnknownTextV1,travelledPeaksV1}from"./🪟️policy/🟦️.ts";'),
('aside:Map<string,string>;','aside:Map<string,{source:string;identity:string}>;'),
('if(retiredSpill(rel)){if(!row.isFile())throw Error("Owned retired spill file required");proof.rows.set(child,{...physicalRow(proof,child,"retired"),hash:"spill",trusted:true,spill:true});continue;}','if(retiredSpill(rel)){if(!row.isFile())throw Error("Owned retired spill file required");const spilled=physicalRow(proof,child,"retired");if(spilled.bytes<=schema.definitions.SetAside.const.travelledSpillMaximumBytes&&travelledPeaksV1(smallBytes(proof,spilled))){proof.rows.set(child,{...spilled,hash:"spill",trusted:true,spill:true});continue;}}'),
('proof.aside.set(id,plan.source);','proof.aside.set(id,{source:plan.source,identity:plan.identity});'),
('if(inside(row.path,catalog))throw Error("Unknown graph retirement catalog member");row.kind=','if(inside(row.path,catalog)){keepUnknown(proof,catalog,row.path);setAsideBuildGraphRetirementRowsV1([row],row.path,row.path,sep);continue;}row.kind='),
('for(const directory of proof.directories.values())if(dirname(directory.path)===catalog&&!/^[a-f0-9]{64}\\.d$/u.test(directory.path.slice(catalog.length+1)))throw Error("Unknown graph retirement directory");for(const directory of proof.directories.values())if(dirname(directory.path)===catalog&&!proof.intents.has(directory.path.slice(-66,-2))&&!proof.aside.has(directory.path.slice(-66,-2)))throw Error("Unbound graph retirement directory");','for(const directory of proof.directories.values())if(dirname(directory.path)===catalog){const id=directory.path.slice(-66,-2);if(!/^[a-f0-9]{64}\\.d$/u.test(directory.path.slice(catalog.length+1))||!proof.intents.has(id)&&!proof.aside.has(id))keepUnknown(proof,catalog,directory.path);}'),
('for(const source of proof.aside.values())protectedSources.add(source);','for(const{source,identity}of proof.aside.values())if(directoryIdentity(proof,join(image.root,...source.split("/")))===identity)protectedSources.add(source);'),
('const asideSaid=new Set<string>();\n','''const asideSaid=new Set<string>();
/** 🧺️ Keeps a catalog entry no record binds: it is named once per process, and while it is there every closure leaf is retained, since what it references is unknown. */
function keepUnknown(proof:Proof,catalog:string,path:string):void{
 const entry=join(catalog,path.slice(catalog.length+1).split(sep)[0]!);proof.retainAll=true;
 if(!asideSaid.has(entry)){asideSaid.add(entry);process.stderr.write(buildGraphRetirementUnknownTextV1(entry)+"\\n");}
}
''')])

C='🧪️tests/♻️groups/🧰️common/🟦️.ts'
edit(C,[
('foreign:["manifest-changed","member-changed","ancestor-changed","new-member"]','foreign:["manifest-changed","member-changed","ancestor-changed","new-member","cleanup-again"]'),
('const memberFs=','''type CleanV1=()=>Promise<Readonly<{retiredFiles:number;partial?:true}>>;
/** ⏳️ Runs a clean-up until it is no longer partial (its window of 15 s expired) and answers the files it retired. */
async function settledV1(clean:CleanV1):Promise<number>{
 let retiredFiles=0;
 for(let turn=0;turn<8;turn++){const result=await clean();retiredFiles+=result.retiredFiles;if(!result.partial)return retiredFiles;}
 throw Error("Graph clean-up stayed partial");
}
/** 📸️ Every entry below a retirement catalog with the bytes of its files. */
const catalogV1=(catalog:string)=>(readdirSync(catalog,{recursive:true})as string[]).sort().map(name=>{const path=join(catalog,name);return[name,lstatSync(path).isDirectory()?null:readFileSync(path,"base64")];});

const memberFs='''),
('if(scenario==="member-changed")writeFileSync(join(retired,pack),"changed");','if(scenario==="member-changed"||scenario==="cleanup-again")writeFileSync(join(retired,pack),"changed");'),
('if(["member-changed","ancestor-changed","new-member"].includes(scenario)){','if(["member-changed","ancestor-changed","new-member","cleanup-again"].includes(scenario)){'),
('await invoke();expect(kept()).toEqual(before);expect(existsSync(source)).toBe(true);await fixture.withWriter(async()=>publish());await fixture.withMaintenance((later,held)=>captureBuildGraphClosureProofV1(later,held));return;}','''await settledV1(invoke);expect(kept()).toEqual(before);expect(existsSync(source)).toBe(true);
    followUp=async()=>{
     const again=()=>fixture.withMaintenance(async(later,held)=>{const space=await nativeImageFreshSpaceV1(later.root,later.filesystemBytes,held.control.signal);await settledV1(()=>retireBuildGraphOptionalGroupsHeadroomV1(later,held,{minimumAvailableBytes:space.bavail*space.bsize+1048576}));});
     if(scenario==="cleanup-again"){await again();expect(kept()).toEqual(before);}
     await fixture.withWriter(async()=>publish());await fixture.withMaintenance((later,held)=>captureBuildGraphClosureProofV1(later,held));
     if(scenario==="cleanup-again"){await again();expect(existsSync(directory)).toBe(false);expect(kept()).toEqual(before);}
    };return;}'''),
('  const action=async()=>{','  let followUp:(()=>Promise<void>)|undefined;\n  const action=async()=>{'),
('  await action();if(scenario==="known-missing-pack")','  await action();await followUp?.();if(scenario==="known-missing-pack")'),
('result=await retireBuildGraphOptionalGroupsHeadroomV1(image,custody,{minimumAvailableBytes:free.bavail*free.bsize+1048576});expect(result.retiredFiles).toBeGreaterThan(0);expect(existsSync(join(fixture.root,"retired"))','retired=await settledV1(()=>retireBuildGraphOptionalGroupsHeadroomV1(image,custody,{minimumAvailableBytes:free.bavail*free.bsize+1048576}));expect(retired).toBeGreaterThan(0);expect(existsSync(join(fixture.root,"retired"))'),
('for(const scenario of ["settles","foreign-member"])','for(const scenario of ["settles","foreign-member","foreign-spill"])'),
('''if(scenario==="foreign-member")writeFileSync(join(catalog,readdirSync(catalog).find(name=>name.endsWith(".d"))!,"unknown"),"foreign");''','''const travelled=join(catalog,readdirSync(catalog).find(name=>name.endsWith(".d"))!);
  if(scenario==="foreign-member")writeFileSync(join(travelled,"unknown"),"foreign");
  if(scenario==="foreign-spill")writeFileSync(join(travelled,"owner-peaks.json"),"somebody else wrote this");'''),
('if(scenario==="foreign-member"){await expect(invoke()).rejects.toThrow(/^Retired graph member changed$/u);return;}const result=await invoke();expect(result.retiredFiles).toBeGreaterThan(0);','if(scenario!=="settles"){const before=catalogV1(catalog);await settledV1(invoke);await settledV1(invoke);expect(catalogV1(catalog)).toEqual(before);return;}expect(await settledV1(invoke)).toBeGreaterThan(0);')])

A='🧪️tests/🧺️set-aside/'
d=json.load(open(S+A+'🔣️.json',encoding='utf8'))
d['peaks']=[{"text":"{\"language:cargo\":[1,2,3]}","travels":True},{"text":"{}","travels":True},{"text":"somebody else wrote this","travels":False},{"text":"[1,2,3]","travels":False},{"text":"{\"a\":1}","travels":False},{"text":"{\"a\":[-1]}","travels":False},{"text":"{\"a\":[\"1\"]}","travels":False}]
json.dump(d,open(S+A+'🔣️.json','w',encoding='utf8'),ensure_ascii=False,indent=1)
edit(A+'🟦️.test.ts',[('setAsideBuildGraphRetirementRowsV1}from"../../🪟️policy/🟦️.ts";','setAsideBuildGraphRetirementRowsV1,travelledPeaksV1,buildGraphRetirementUnknownTextV1}from"../../🪟️policy/🟦️.ts";')])
with open(S+A+'🟦️.test.ts','a',encoding='utf8') as f: f.write('''
test("only well-formed owner peaks within the bound travel with a group",()=>{
 for(const row of fixture.peaks)expect(travelledPeaksV1(new TextEncoder().encode(row.text)),row.text).toBe(row.travels);
 expect(travelledPeaksV1(new TextEncoder().encode('{"a":['+"1,".repeat(1<<19)+'1]}'))).toBe(false);
});

test("an unknown catalog entry is named as kept in English and German",()=>{
 const text=buildGraphRetirementUnknownTextV1("retired/aa.d.old");
 for(const part of["retired/aa.d.old","is not known and was kept","ist unbekannt und bleibt erhalten"])expect(text).toContain(part);
});
''')
print('applied')
