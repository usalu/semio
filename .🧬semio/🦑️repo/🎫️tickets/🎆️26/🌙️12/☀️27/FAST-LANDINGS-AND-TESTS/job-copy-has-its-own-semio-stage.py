"""🔒️ Builds `job-copy-has-its-own-semio-stage`: every land overlay holds its own nearly empty `.🧬semio` instead of a link to the live one. Page section 12.1 and 13. Usage: python3 -I job-copy-has-its-own-semio-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='job-copy-has-its-own-semio-stage';S=H+ID+'/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/';O=L+'🪟️overlay/';LIST=O+'🎫️ticket-reads/';CASE=O+'🧪️tests/🔒️private/'
SOURCE=os.environ.get('SEMIO_STAGE_SOURCE',R);HERE=os.path.dirname(os.path.abspath(__file__))+'/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def edit(p,*pairs):
    b=open(SOURCE+p if os.path.exists(SOURCE+p) else R+p,'rb').read();bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

edit(L+'🔣️.json',('"links": ["node_modules", ".cache", ".nx", "✏️s", ".🧬semio"],','''"links": ["node_modules", ".cache", ".nx", "✏️s"],
    "private": {".🧬semio": {"links": ["🦑️repo/⚡️cache"], "folders": ["🦑️repo/🎫️tickets", "🦑️repo/🎯️goals", "🦑️repo/🚧️blockers"], "copies": ["🦑️repo/📋️config.toml"]}},'''))
edit(L+'🧬️schema/🔣️.json',
('"rootFiles", "links", "inputs",','"rootFiles", "links", "private", "inputs",'),
('"mirrors": {"type": "object", "additionalProperties": {"type": "integer", "minimum": 1}},\n','''"mirrors": {"type": "object", "additionalProperties": {"type": "integer", "minimum": 1}},
            "private": {"description": "EN: Top folders an overlay holds as its own, never cloned and never linked whole: the members in `links` stay links to the live ones, `folders` exist empty, `copies` are copied; a staged path below the folder is written on top. DE: Oberste Ordner, die ein Overlay als eigene hält, nie geklont und nie als Ganzes verknüpft: die Einträge in `links` bleiben Verknüpfungen auf die echten, `folders` sind leer vorhanden, `copies` werden kopiert; ein vorbereiteter Pfad darunter wird darüber geschrieben.", "type": "object", "additionalProperties": {"type": "object", "additionalProperties": false, "required": ["links", "folders", "copies"], "properties": {"links": {"type": "array", "items": {"type": "string", "minLength": 1}}, "folders": {"type": "array", "items": {"type": "string", "minLength": 1}}, "copies": {"type": "array", "items": {"type": "string", "minLength": 1}}}}},
'''))

KEEPS='function landEmptyKeepingDependenciesV1' in open(SOURCE+O+'🟦️.ts' if os.path.exists(SOURCE+O+'🟦️.ts') else R+O+'🟦️.ts',encoding='utf8').read()
edit(O+'🟦️.ts',
('import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";\n','import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";\nimport {landTicketReadsV1} from "./🎫️ticket-reads/🟦️.ts";\n'),
('/** 🪞️ Mirrors the first `depth` levels','''/** 🔐️ The rule of a top folder an overlay holds as its own.
 * @see ../🧬️schema/🔣️.json `overlay.private` */
export type LandPrivateV1=Readonly<{links:readonly string[];folders:readonly string[];copies:readonly string[]}>;
const landPrivatesV1=(limits:LandPolicyV1):Record<string,LandPrivateV1>=>limits.overlay.private as Record<string,LandPrivateV1>;

/** 🧷️ Removes what is at `path` without following a link at it: a link or junction is unlinked and its target stays untouched. */
export function landDiscardV1(path:string):void{
 if(lstatSync(path,{throwIfNoEntry:false})?.isSymbolicLink())unlinkSync(path);else rmSync(path,{recursive:true,force:true});
}

/** 🔒️ Gives an overlay its own private top folders, so that what a run writes there by a path below the overlay never reaches the live tree. A link left by an earlier build is unlinked first, because a path through it would be a path into the live tree. A member a stage writes below is cloned instead of linked. Still open, the next piece: the linked `⚡️cache` lets a run write into the tool store of the machine. */
export async function landPrivateFoldersV1(root:string,overlay:string,changeset:LandChangesetV1,limits:LandPolicyV1,clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>,signal?:AbortSignal):Promise<void>{
 const reads=landTicketReadsV1(root,changeset);
 for(const [folder,rule] of Object.entries(landPrivatesV1(limits))){
  const source=join(root,folder),target=join(overlay,folder);
  if(lstatSync(target,{throwIfNoEntry:false})?.isSymbolicLink())unlinkSync(target);
  if(!existsSync(source))continue;
  for(const name of ["",...rule.folders])mkdirSync(join(target,name),{recursive:true});
  for(const name of rule.links){
   const from=join(source,name),to=join(target,name);
   if(!existsSync(from))continue;
   mkdirSync(dirname(to),{recursive:true});
   if(changeset.entries.some(entry=>entry.path.startsWith(`${folder}/${name}/`))){landDiscardV1(to);await clone(realpathSync(from),to,signal);}
   else landSymlinkV1(realpathSync(from),to,"junction");
  }
  await landCopyInputsV1(root,overlay,[...rule.copies.map(name=>`${folder}/${name}`),...reads.filter(path=>path.startsWith(folder+"/"))],clone,signal);
 }
}

/** 🪞️ Mirrors the first `depth` levels'''),
(' for(const name of limits.overlay.links)if(existsSync(join(root,name))&&',' for(const name of limits.overlay.links)if(!(name in landPrivatesV1(limits))&&existsSync(join(root,name))&&'),
(' if(rust)for(const name of limits.overlay.rustRoots){top.add(name);staged.add(name);}\n',' if(rust)for(const name of limits.overlay.rustRoots){top.add(name);staged.add(name);}\n for(const name of Object.keys(landPrivatesV1(limits)))top.delete(name);\n'),
('if(!kept){rmSync(folder,{recursive:true,force:true});return false;}','if(!kept){landDiscardV1(folder);return false;}') if KEEPS else ('!limits.overlay.rustRoots.includes(name))rmSync(join(overlay,name),{recursive:true,force:true});','!limits.overlay.rustRoots.includes(name))landDiscardV1(join(overlay,name));'),
(' for(const entry of changeset.entries){\n  const path=resolve(overlay,entry.path);',' await landPrivateFoldersV1(root,overlay,changeset,limits,clone,ports.signal);\n for(const entry of changeset.entries){\n  const path=resolve(overlay,entry.path);'))

edit(L+'🎭️stage-run/🟦️.ts',(' return {...policy,overlay:{...policy.overlay,links:outside(policy.overlay.links),rustRoots:outside(policy.overlay.rustRoots)}} as LandPolicyV1;',
' return {...policy,overlay:{...policy.overlay,links:outside(policy.overlay.links),rustRoots:outside(policy.overlay.rustRoots),private:Object.fromEntries(Object.entries(policy.overlay.private).filter(([name])=>!rule.realFolders.includes(name)))}} as LandPolicyV1;'))

edit(L+'🔬️gates/🟦️.ts',
('import {landDanglingSplitV1,type LandDanglingV1} from "./🧵️dangling/🟦️.ts";\n','import {landDanglingSplitV1,type LandDanglingV1} from "./🧵️dangling/🟦️.ts";\nimport {LAND_TICKET_READS_FILE_V1,landUnlistedTicketReadsV1} from "../🪟️overlay/🎫️ticket-reads/🟦️.ts";\n'),
(' await timed("dangling-imports",reached.length||jsonWritten.length?undefined:"skip.scripts",async()=>{\n',' const unlisted=landUnlistedTicketReadsV1(input.root,input.changeset);\n await timed("dangling-imports",reached.length||jsonWritten.length||unlisted.length?undefined:"skip.scripts",async()=>{\n'),
('passed:!caused.length&&!repeated.length,liveRed:excused.length>0,lines:[...caused,...repeated].map(row=>row.line),kept:excused,blame:[...caused,...repeated].map(row=>row.file)};',
 'passed:!caused.length&&!repeated.length&&!unlisted.length,liveRed:excused.length>0,lines:[...caused,...repeated].map(row=>row.line).concat(unlisted.map(row=>text("dangling.ticket-read",{...row,list:LAND_TICKET_READS_FILE_V1}))),kept:excused,blame:[...caused,...repeated,...unlisted].map(row=>row.file)};'))
edit(L+'📖️texts/🔣️.json',('"dangling.row": {','"dangling.ticket-read": {\n      "en": "{file} names the ticket file {path}, which no overlay holds: move its text beside the test, or add a row to {list}",\n      "de": "{file} nennt die Ticketdatei {path}, die kein Overlay enthält: den Text neben den Test verschieben oder eine Zeile in {list} ergänzen"\n    },\n    "dangling.row": {'))

P='.🧬semio/🦑️repo/🎫️tickets/🎆️26/'
READERS=json.load(open(HERE+'job-copy-readers.json',encoding='utf8')) if os.path.exists(HERE+'job-copy-readers.json') else {}
def row(p,en,de):
    assert os.path.exists(R+P+p),p
    ticket,name=p.split('/')[2],p.split('/')[-1]
    for f in READERS[P+p]:
        text=open(R+f,encoding='utf8').read();assert ticket in text and name in text,(p,f)
    return {"path":P+p,"belongs":{"en":en,"de":de},"readers":READERS[P+p]}
def evidence(p):return row(p,"a fixture of 📚️library/🧪️tests/📜️historical-document-evidence","ein Fixture von 📚️library/🧪️tests/📜️historical-document-evidence")
def beside(p,en,de):return row(p,en,de)
def fixture(p,who):return row(p,f"a fixture beside {who}",f"ein Fixture neben {who}")
def helper(p,who):return row(p,f"a helper file beside {who}",f"eine Hilfsdatei neben {who}")
W='🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/';A='🌙️10/☀️14/ABSTRACT-REPO-BUILD-TOOLS-AND-ADD-BAZEL/';V='🌙️08/☀️12/SEMANTIC-MUTATIONS-DIRECT-LEAF-OVERHAUL/'
DEV='📚️library/🎛️commands/🛠️dev process custody test';TWO='✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human';MUT='the mutation tests of 🏅️standards (their 🧪️tests)'
reads=[
 fixture('🌙️05/☀️15/BOARD-REACT-RECONCILER/_tmp/package.json','the taxonomy-loading test (a made-up path in its vectors will do)'),
 evidence('🌙️06/☀️06/INFINITE-WORLD-2D-REFERENCES/2d_references_on_grid_ff798114.plan.md'),
 fixture(W+'process-two-client-edit.json',TWO),fixture(W+'process-two-client-reconnect.json',TWO),fixture(W+'process-two-peer-receipts.json',TWO),
 helper(W+'process-two-peer-cross-undo.ts',DEV),helper(W+'process-two-peer-edit.ts',DEV),helper(W+'process-two-peer-journeys.ts',DEV),
 evidence('🌙️08/☀️06/OS-EXCLUSIVE-STATE-AUTHORITY/🧪m3-plugin-component.pre-patch.rs'),
 evidence('🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/📓️w2-schema-api.md'),
 fixture(V+'📓️taxonomy.md',MUT),fixture(V+'📓️derivation-rules.md',MUT),
 *[evidence('🌙️08/☀️16/FULL-STDIO-ARTIFACT-STANDARDS-CODECS-INFERENCES-AND-MUTATIONS/'+n) for n in ['Cargo.toml','derive-dwg-fixture.c','generate_w1_a_gltf_create_scene.mjs','📓️w1-gltf-create-scene-frozen-audit.md']],
 evidence('🌙️08/☀️17/END-TO-END-TAXONOMY-NORMALIZATION/📓️goal-session-status.md'),
 *[evidence('🌙️08/☀️17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME/'+n) for n in ['terra-number-deasync.py','🎫️ticket.json','📌️important.md']],
 helper('🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/scheduled-grant-need-oracle.py','🏗️build/🗓️scheduler/🧪️tests (its 🐍️.py oracle)'),
 fixture(A+'asset-publication/🧬️schema.json','the dependency storage reading test'),
 fixture(A+'graph-purpose','the nx graph enforcement test'),
 fixture(A+'parent-factory','the budget parent test'),
 fixture(A+'tooling-diagnostic','the dependency storage reading test'),
 row('🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1122-dist/proof',"a fixture workspace beside 🦀️cargo/🧮️manifest-closure/🧪️tests","ein Fixture-Arbeitsbereich neben 🦀️cargo/🧮️manifest-closure/🧪️tests"),
]
new(LIST+'🔣️.json','{"version": 1, "reads": [\n'+',\n'.join(' '+json.dumps(r,ensure_ascii=False) for r in sorted(reads,key=lambda r:r['path']))+'\n]}\n')
new(LIST+'🧬️schema/🔣️.json',dumps({"$schema":"http://json-schema.org/draft-07/schema#","$id":"semio:land-ticket-reads","title":"What tests still read from tickets: copied into every land overlay; the list only shrinks","type":"object","additionalProperties":False,"required":["version","reads"],"properties":{"version":{"const":1},"reads":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["path","belongs","readers"],"properties":{"readers":{"type":"array","minItems":1,"items":{"type":"string","minLength":1}},"path":{"type":"string","pattern":"^\\.🧬semio/🦑️repo/🎫️tickets/(?!.*(^|/)\\.\\.(/|$)).+$"},"belongs":{"type":"object","additionalProperties":False,"required":["en","de"],"properties":{"en":{"type":"string","minLength":1},"de":{"type":"string","minLength":1}}}}}}}}))
new(LIST+'🟦️.ts','''import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import type {LandChangesetV1} from "../../🟦️.ts";

/** 📍️ Where the list of what tests still read from tickets is changed, relative to the checkout.
 * @see ./🧬️schema/🔣️.json */
export const LAND_TICKET_READS_FILE_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🎫️ticket-reads/🔣️.json";

/** 🎫️ The ticket files and folders an overlay copies, from the list of the checkout being built: a staged list is the list of its own overlay. */
export function landTicketReadsV1(root:string,changeset:Pick<LandChangesetV1,"bytes">):readonly string[]{
 const file=join(root,LAND_TICKET_READS_FILE_V1),bytes=changeset.bytes.get(LAND_TICKET_READS_FILE_V1)??(existsSync(file)?readFileSync(file):undefined);
 return bytes===undefined?[]:(JSON.parse(new TextDecoder().decode(bytes)) as {reads:{path:string}[]}).reads.map(row=>row.path);
}

const testSource=(path:string):boolean=>/\\.(?:ts|tsx|py|rs|mjs)$/u.test(path)&&(path.includes("/🧪️tests/")||path.split("/").at(-1)!.includes(".test."));

/** 🚧️ The ticket files a staged test file names that no overlay will hold: there in the live checkout and not listed. Only the staged test files are read. */
export function landUnlistedTicketReadsV1(root:string,changeset:Pick<LandChangesetV1,"entries"|"bytes">):readonly Readonly<{file:string;path:string}>[]{
 const listed=landTicketReadsV1(root,changeset);
 return changeset.entries.filter(entry=>entry.op==="write"&&testSource(entry.path)).flatMap(entry=>landTicketMentionsV1(new TextDecoder().decode(changeset.bytes.get(entry.path)!)).filter(path=>!listed.some(row=>path===row||path.startsWith(row+"/"))&&existsSync(join(root,path))).map(path=>({file:entry.path,path})));
}

/** 🔎️ The ticket files or folders below a ticket that a source text names literally outside its comments; a ticket's generated output is not an input. A path built from parts is not seen. */
export function landTicketMentionsV1(text:string):readonly string[]{
 const found=new Set<string>();
 for(const line of text.split("\\n")){
  if(/^\\s*(?:\\*|\\/\\*\\*|\\/\\/|#)|@see/u.test(line))continue;
  for(const match of line.matchAll(/\\.🧬semio\\/🦑️repo\\/🎫️tickets\\/[^"'`$\\n\\\\()*:[\\]{}<>|,;]+/gu)){
   const path=match[0].replace(/[/ .]+$/u,""),parts=path.split("/").slice(3);
   if(parts.length>=5&&!parts.includes("..")&&!parts.includes("🗑️generated"))found.add(path);
  }
 }
 return [...found].sort();
}
''')
T_='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️01/☀️02/SOME-TICKET'
mentions={"texts":[
 {"name":"a read","text":f'const a=join(root,"{T_}/input.md");',"found":[T_+"/input.md"]},
 {"name":"a relative read","text":f'resolve(import.meta.dirname,"../../{T_}/proof/")',"found":[T_+"/proof"]},
 {"name":"comments","text":f' * @see ../{T_}/note.md\n// {T_}/note.md\n# {T_}/note.md\n/** {T_}/note.md */',"found":[]},
 {"name":"output","text":f'"{T_}/🗑️generated/out.json"',"found":[]},
 {"name":"the ticket folder alone","text":f'"{T_}"',"found":[]},
 {"name":"a template stops at its hole","text":'`'+T_+'/${name}`',"found":[]}],
 "stage":{"live":[T_+"/listed.md",T_+"/other.md"],"listed":[T_+"/listed.md"],"files":[
  {"path":"m/🧪️tests/🟦️.ts","text":f'read("{T_}/listed.md")',"refused":[]},
  {"path":"m/🧪️tests/🐍️.py","text":f'open("{T_}/other.md")',"refused":[T_+"/other.md"]},
  {"path":"m/thing.test.ts","text":f'"{T_}/other.md"',"refused":[T_+"/other.md"]},
  {"path":"m/code.ts","text":f'"{T_}/other.md"',"refused":[]},
  {"path":"m/🧪️tests/made-up.ts","text":f'"{T_}/absent.md"',"refused":[]}]}}
new(LIST+'🧪️tests/🔣️.json',dumps(mentions))
new(LIST+'🧪️tests/🐍️.py','''"""🎫️ Independent Python oracle of `🔣️.json`: the ticket paths a source text names outside its comments. Usage: python3 -I 🐍️.py"""
import json,os,re
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
HEAD=".🧬semio/🦑️repo/🎫️tickets/"
def mentions(text):
    out=set()
    for line in text.split("\\n"):
        if line.lstrip().startswith(("*","/**","//","#")) or "@see" in line: continue
        for piece in line.split(HEAD)[1:]:
            path=(HEAD+re.split(r"""["'`$\\\\()*:\\[\\]{}<>|,;]""",piece)[0]).rstrip("/ .")
            parts=path[len(HEAD):].split("/")
            if len(parts)>=5 and ".." not in parts and "🗑️generated" not in parts: out.add(path)
    return sorted(out)
S=F["stage"]
def refused(row):
    tests=re.search(r"\\.(ts|tsx|py|rs|mjs)$",row["path"]) and ("/🧪️tests/" in row["path"] or ".test." in row["path"].split("/")[-1])
    return [p for p in mentions(row["text"]) if p in S["live"] and not any(p==x or p.startswith(x+"/") for x in S["listed"])] if tests else []
print(json.dumps({"texts":[mentions(row["text"]) for row in F["texts"]],"stage":[refused(row) for row in S["files"]]}))
''')
new(LIST+'🧪️tests/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {LAND_TICKET_READS_FILE_V1,landTicketMentionsV1,landUnlistedTicketReadsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import list from "../🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const root=join(import.meta.dirname,"../".repeat(10));
const put=(base:string,path:string,text:string)=>{mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);};

test("mentions and refusals are those of the Python oracle",()=>{
 const live=mkdtempSync(join(tmpdir(),"semio-ticket-reads-"));
 try{
  for(const path of vectors.stage.live)put(live,path,"-");
  const staged=new Map([[LAND_TICKET_READS_FILE_V1,new TextEncoder().encode(JSON.stringify({version:1,reads:vectors.stage.listed.map(path=>({path}))}))]]);
  const refused=vectors.stage.files.map(row=>landUnlistedTicketReadsV1(live,{entries:[{path:row.path,op:"write",base:null,after:null,area:"test"}],bytes:new Map([...staged,[row.path,new TextEncoder().encode(row.text)]])}).map(found=>found.path));
  const mentions=vectors.texts.map(row=>landTicketMentionsV1(row.text));
  const run=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(mentions).toEqual(vectors.texts.map(row=>row.found));
  expect(refused).toEqual(vectors.stage.files.map(row=>row.refused));
  expect(JSON.parse(run.stdout)).toEqual({texts:mentions,stage:refused});
 }finally{rmSync(live,{recursive:true,force:true});}
});

test("every row of the list is there and is still read by the files it names",()=>{
 expect(validateJsonSchemaSubset(schema,list,schema as never)).toEqual([]);
 expect(new Set(list.reads.map(row=>row.path)).size).toBe(list.reads.length);
 const stale=list.reads.flatMap(row=>{
  const parts=row.path.split("/");
  const unread=row.readers.filter(file=>{const text=existsSync(join(root,file))?readFileSync(join(root,file),"utf8"):"";return !text.includes(parts[6]!)||!text.includes(parts.at(-1)!);});
  return [...existsSync(join(root,row.path))?[]:[`${row.path} is not there`],...unread.map(file=>`${file} no longer reads ${row.path}`)];
 });
 expect(stale).toEqual([]);
});
''')

TK='.🧬semio/🦑️repo/'
G=TK+'🎯️goals/🎆️26/OPEN-GOAL/🎯️goal.json';Y=TK+'🎫️tickets/🎆️26/🌙️01/☀️02/'
case={"live":{TK+"📋️config.toml":"config\n",G:'{"status":"open"}\n',Y+"LISTED/input.md":"input\n",Y+"OTHER/note.md":"note\n",TK+"🚧️blockers/one.json":"{}\n",TK+"⚡️cache/tools/tool":"tool\n"},
 "reads":[Y+"LISTED/input.md"],
 "present":[TK+"📋️config.toml",Y+"LISTED/input.md",TK+"⚡️cache/tools/tool"],"absent":[G,Y+"OTHER/note.md",TK+"🚧️blockers/one.json"],
 "writes":[{"name":"a job opens a ticket","path":Y+"NEW-TICKET/🎫️ticket.json","reaches":False},{"name":"a job closes a goal","path":G,"reaches":False},{"name":"a job changes the config","path":TK+"📋️config.toml","reaches":False},{"name":"a job changes a listed input","path":Y+"LISTED/input.md","reaches":False},{"name":"a job reports a blocker","path":TK+"🚧️blockers/two.json","reaches":False},{"name":"the next piece: the linked cache is still writable","path":TK+"⚡️cache/tools/written","reaches":True}]}
new(CASE+'🔣️.json',dumps(case))
new(CASE+'🐍️.py','''"""🔒️ Independent Python oracle of `🔣️.json`: builds the private folder beside a live tree, over a link an earlier build left, writes through it and says which writes reach the live tree. Usage: python3 -I 🐍️.py"""
import json,os,shutil,sys,tempfile
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
CACHE=".🧬semio/🦑️repo/⚡️cache"
def put(base,path,text):
    full=os.path.join(base,path);os.makedirs(os.path.dirname(full),exist_ok=True)
    open(full,"w",encoding="utf8").write(text)
def link(target,path):
    if sys.platform=="win32":
        import _winapi;_winapi.CreateJunction(target,path)
    else: os.symlink(target,path)
def unlink(path):
    os.rmdir(path) if sys.platform=="win32" else os.unlink(path)
with tempfile.TemporaryDirectory() as base:
    live,copy=os.path.join(base,"live"),os.path.join(base,"copy")
    for path,text in F["live"].items(): put(live,path,text)
    os.makedirs(copy);old=os.path.join(copy,".🧬semio");link(os.path.join(live,".🧬semio"),old)
    unlink(old);os.makedirs(os.path.join(copy,".🧬semio","🦑️repo"))
    link(os.path.join(live,CACHE),os.path.join(copy,CACHE))
    for path in [".🧬semio/🦑️repo/📋️config.toml",*F["reads"]]:
        os.makedirs(os.path.dirname(os.path.join(copy,path)),exist_ok=True);shutil.copy(os.path.join(live,path),os.path.join(copy,path))
    held=[os.path.exists(os.path.join(copy,path)) for path in F["present"]+F["absent"]]
    reaches=[]
    for row in F["writes"]:
        put(copy,row["path"],"written by the job\\n")
        full=os.path.join(live,row["path"])
        reaches.append(os.path.exists(full) and open(full,encoding="utf8").read()=="written by the job\\n")
    print(json.dumps({"held":held,"reaches":reaches}))
''')
new(CASE+'🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landBuildOverlayV1} from "../../🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../../../🟦️.ts";
import {LAND_TICKET_READS_FILE_V1} from "../../🎫️ticket-reads/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const tree=(root:string,at="",found:Record<string,string>={}):Record<string,string>=>{
 for(const name of readdirSync(join(root,at))){
  const path=at?`${at}/${name}`:name,stat=lstatSync(join(root,path));
  if(stat.isSymbolicLink())found[path]="-> "+readlinkSync(join(root,path));
  else if(stat.isDirectory()){found[path]="/";tree(root,path,found);}
  else found[path]=readFileSync(join(root,path)).toString("base64");
 }
 return found;
};
const changeset:LandChangesetV1={stage:{version:1,id:"private",lane:"agent",title:"private",bases:{},deletes:[]},entries:[],bytes:new Map()};
const policy=(links:readonly string[]=[]):LandPolicyV1=>{const base=readLandPolicyV1();return {...base,overlay:{...base.overlay,roots:["🧰️framework"],rustRoots:[],rootFiles:[],inputs:[],links:[...links]}} as LandPolicyV1;};
const scene=async(run:(live:string,overlay:string,expected:Record<string,string>)=>Promise<void>)=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-private-"))),live=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  for(const [path,text] of Object.entries(vectors.live))put(live,path,text);
  put(live,LAND_TICKET_READS_FILE_V1,JSON.stringify({version:1,reads:vectors.reads.map(path=>({path,belongs:{en:"-",de:"-"}}))}));
  await run(live,overlay,tree(live));
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const written="written by the job\\n";
const writes=(live:string,overlay:string):boolean[]=>vectors.writes.map(row=>{put(overlay,row.path,written);return existsSync(join(live,row.path))&&readFileSync(join(live,row.path),"utf8")===written;});
const held=(overlay:string):boolean[]=>[...vectors.present,...vectors.absent].map(path=>existsSync(join(overlay,path)));
const expectedHeld=[...vectors.present.map(()=>true),...vectors.absent.map(()=>false)];
const reaches=vectors.writes.map(row=>row.reaches);
const untouched=(live:string,expected:Record<string,string>)=>{for(const row of vectors.writes)if(row.reaches)rmSync(join(live,row.path),{force:true});expect(tree(live)).toEqual(expected);};

test("the Python oracle holds the same files and lets the same writes through",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({held:expectedHeld,reaches});
});

test("a cold and a warm overlay keep what a job writes, and the live tree stays byte for byte",()=>scene(async(live,overlay,expected)=>{
 for(const round of ["cold","warm","warm"]){
  await landBuildOverlayV1(live,overlay,changeset,{},policy());
  expect(lstatSync(join(overlay,".🧬semio")).isSymbolicLink(),round).toBe(false);
  expect(held(overlay),round).toEqual(expectedHeld);
  expect(writes(live,overlay),round).toEqual(reaches);
  untouched(live,expected);
 }
 rmSync(overlay,{recursive:true,force:true});
 expect(tree(live)).toEqual(expected);
}));

test("a link or junction to the live folder left by an earlier build is removed and never followed, warm and cold",()=>scene(async(live,overlay,expected)=>{
 const staged=[vectors.writes[1]!.path,vectors.writes[2]!.path];
 const changed:LandChangesetV1={...changeset,entries:[{path:staged[0]!,op:"write",base:null,after:null,area:"test"},{path:staged[1]!,op:"delete",base:null,after:null,area:"test"}],bytes:new Map([[staged[0]!,new TextEncoder().encode(written)]])};
 for(const warm of [true,false]){
  await landBuildOverlayV1(live,overlay,changeset,{},policy());
  rmSync(join(overlay,".🧬semio"),{recursive:true,force:true});
  symlinkSync(join(live,".🧬semio"),join(overlay,".🧬semio"),"junction");
  let early=0;
  await landBuildOverlayV1(live,overlay,changed,{warm,synced:()=>{early++;expect(lstatSync(join(overlay,".🧬semio"),{throwIfNoEntry:false}),"the old link is gone before anything is filled").toBeUndefined();}},policy());
  expect(early).toBeGreaterThan(0);
  expect(lstatSync(join(overlay,".🧬semio")).isSymbolicLink()).toBe(false);
  expect(tree(live)).toEqual(expected);
 }
}));

test("a policy that still lists the private folder among its links gets the private folder and the live tree stays",()=>scene(async(live,overlay,expected)=>{
 await landBuildOverlayV1(live,overlay,changeset,{},policy([".🧬semio"]));
 expect(lstatSync(join(overlay,".🧬semio")).isSymbolicLink()).toBe(false);
 expect(writes(live,overlay)).toEqual(reaches);
 untouched(live,expected);
}));
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A land overlay has its own .🧬semio","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files',len(reads),'reads')
