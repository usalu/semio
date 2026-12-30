# Land restoration candidate, 00:26

The live-only lines previously counted are replacements of retained lines in the same 15 regression hunks; no independent insertion hunk exists. They simplify away the earlier compact implementation rather than add separate functionality. The exact candidate below is therefore the retained promoted byte content for both files, conditional on owner review and revalidation of all adjacent consumers. This comparison alone cannot establish intent or explain why the later live version appeared.

Manifest: `.🧬semio/🦑️repo/⚡️cache/implementation/421345dbf2f90e64/cb5aaa8c4999c024f2d0e4b6f4b20ae6666c5cab368fed1dd1a5743bbbde9cb8.json`; seal is same basename `.seal.json`. The content root is `.🧬semio/🦑️repo/⚡️cache/implementation/contents`; each exact object is `<first-two-hex>/<full-sha256>`.

The root diff restores bounded object reads, stage receipt and closure/group identities, source and inventory pins, absolute path and object validation. The schema restores matching fields. Full exact current-to-candidate diff follows. Existing native stage and land tests, full source/base review, and governed repromotion remain necessary; no change applied.

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts`

Current SHA-256 `74cc302e812cb66e6f42c03d5adacb91b7c89937bf2c5142b7eab8d5b5266b17`; candidate SHA-256 `1ad30a1ad6e032e7c038abdd5770be4f74c4772d7280f7c1f927151fda8ed5e7`.

```diff
--- current/🟦️.ts
+++ candidate/🟦️.ts
@@ -1,6 +1,6 @@
 import {spawnSync} from "node:child_process";
 import {createHash} from "node:crypto";
-import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,mkdtempSync,fstatSync,openSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,writeSync} from "node:fs";
+import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,mkdtempSync,fstatSync,lstatSync,openSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,writeSync} from "node:fs";
 import {homedir,tmpdir} from "node:os";
 import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
 import policy from "./🔣️.json" with {type:"json"};
@@ -20,7 +20,7 @@
 /** 📝️ The closed arguments of `repo land`. */
 export type LandOptionsV1=Readonly<{words:readonly string[];json:boolean;dryRun:boolean;outage:boolean;rebase:boolean;resolveAddedLines:boolean;noWait:boolean;bench:boolean;list:boolean;hold:boolean;awaitRelease:boolean;lane:string|undefined;title:string|undefined;wave:string|undefined;reason:string|undefined;language:LandLanguageV1|undefined}>;
 /** 🗂️ A staged changeset on disk: the base hash of every path when it was staged, the paths staged for deletion (`null` base = a new file) and the ids of the stages of the same batch it needs landed before it (`after`). */
-export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;bases:Readonly<Record<string,string|null>>;deletes:readonly string[];after?:readonly string[];takesBack?:readonly Readonly<{path:string;reason:string}>[]}>;
+export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;bases:Readonly<Record<string,string|null>>;deletes:readonly string[];objects?:Readonly<Record<string,string>>;requires?:Readonly<Record<string,string>>;closure?:string;sourcePins?:Readonly<Record<string,string|null>>;manifestInventory?:string;lockGroup?:Readonly<{count:number;sha256:string}>;after?:readonly string[];takesBack?:readonly Readonly<{path:string;reason:string}>[]}>;
 /** 🧾️ One change: the content hash it was staged against and the one it leaves. */
 export type LandEntryV1=Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>;
 /** 📦️ A changeset: its entries, the new bytes of every write and, for a path a merge moved onto a newer base, the bytes of that base (`originals`; every other base lies in the stage as `base/<sha256>`). */
@@ -90,7 +90,7 @@
  const base=resolve(root),candidate=isAbsolute(input)?resolve(input):existsSync(resolve(directory,input))&&relative(base,resolve(directory,input)).split(sep)[0]!==".."?resolve(directory,input):resolve(base,input),inside=relative(base,candidate);
  if(inside===""||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw refuseLandV1("invalid","path.outside",{path:input});
  const name=posix(inside);
- if(name.length>limits.limits.maximumPathCharacters)throw refuseLandV1("invalid","path.long",{path:input});
+ if(name.length>limits.limits.maximumPathCharacters||candidate.length>limits.limits.maximumPathCharacters)throw refuseLandV1("invalid","path.long",{path:input});
  if(name.split("/").some(segment=>limits.refusedSegments.includes(segment)))throw refuseLandV1("invalid","path.segment",{path:input});
  return name;
 }
@@ -150,7 +150,7 @@
  const file=join(directory,"stage.json");
  if(!existsSync(file))throw refuseLandV1("missing","stage.missing",{directory});
  let value:unknown;
- try{value=readJson(file);}catch(error){throw refuseLandV1("invalid","stage.invalid",{directory,details:String((error as Error).message).slice(0,rules.limits.diagnosticCharacters)});}
+ try{if(statSync(file).size>rules.limits.maximumBytes)throw Error("stage descriptor too large");value=readJson(file);}catch(error){throw refuseLandV1("invalid","stage.invalid",{directory,details:String((error as Error).message).slice(0,rules.limits.diagnosticCharacters)});}
  const problems=validateLandDocumentV1("Stage",value);
  if(problems.length)throw refuseLandV1("invalid","stage.invalid",{directory,details:problems.slice(0,3).join("; ")});
  return value as LandStageV1;
@@ -158,14 +158,14 @@
 
 /** 📥️ Stages live files into `<directory>/tree/<path>` and remembers the content hash they had (the base); a path that does not exist is a new file. Files already staged keep their edits and their first base. */
 export function landCheckoutV1(root:string,directory:string,paths:readonly string[],meta:Readonly<{lane:string;title:string}>,cwd:string=process.cwd(),limits:LandPolicyV1=rules):Readonly<{stage:LandStageV1;rows:readonly Readonly<{path:string;state:"existing"|"new"}>[]}>{
- const stage=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:meta.lane,title:meta.title,bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},rows:{path:string;state:"existing"|"new"}[]=[];
+ const stage:LandStageV1=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:meta.lane,title:meta.title,bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},rows:{path:string;state:"existing"|"new"}[]=[];
  for(const input of paths){
   const path=landPathV1(root,cwd,input,limits),live=resolve(root,path);
   if(existsSync(live)&&!statSync(live).isFile())throw refuseLandV1("invalid","path.kind",{path:input});
   if(existsSync(live)){
    const bytes=landReadLiveBytesV1(live)!,sha=landHashV1(bytes);
    if(!(path in bases))bases[path]=sha;
-   if(!existsSync(join(directory,"tree",path)))writeAtomic(join(directory,"tree",path),bytes);
+   if(stage.objects===undefined&&!existsSync(join(directory,"tree",path)))writeAtomic(join(directory,"tree",path),bytes);
    if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);
    rows.push({path,state:"existing"});
   }else{if(!(path in bases))bases[path]=null;rows.push({path,state:"new"});}
@@ -177,18 +177,47 @@
 
 /** 🗑️ Stages the deletion of live files: the base is remembered and the staged copy dropped. */
 export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules):LandStageV1{
- const stage=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:"agent",title:"",bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},deletes=new Set(stage.deletes);
+ const stage:LandStageV1=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:"agent",title:"",bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},deletes=new Set(stage.deletes);
+ const objects=stage.objects===undefined?undefined:{...stage.objects};
  for(const input of paths){
   const path=landPathV1(root,cwd,input,limits),sha=liveHash(root,path);
   if(sha===null)throw refuseLandV1("missing","base.gone",{path});
   if(!(path in bases))bases[path]=sha;
   const live=landReadLiveBytesV1(resolve(root,path))!;
   if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);
-  rmSync(join(directory,"tree",path),{force:true});deletes.add(path);
- }
- const next:LandStageV1={...stage,bases,deletes:[...deletes].sort()};
+  if(objects!==undefined)delete objects[path];
+  else rmSync(join(directory,"tree",path),{force:true});
+  deletes.add(path);
+ }
+ const next:LandStageV1={...stage,bases,deletes:[...deletes].sort(),...objects===undefined?{}:{objects}};
  writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));
  return next;
+}
+
+/** 🧱️ Writes a staged file in the stage's chosen representation after recording its live base. */
+export function landStageWriteV1(root:string,directory:string,input:string,bytes:Uint8Array,cwd:string=process.cwd(),limits:LandPolicyV1=rules):void{
+ const path=landPathV1(root,cwd,input,limits),stage=landCheckoutV1(root,directory,[path],{lane:"",title:""},cwd,limits).stage;
+ if(stage.objects===undefined){writeAtomic(join(directory,"tree",path),bytes);return;}
+ const hash=landHashV1(bytes),target=join(directory,"objects",hash);
+ if(!existsSync(target))writeAtomic(target,bytes);
+ const objects={...stage.objects,[path]:hash};
+ writeAtomic(join(directory,"stage.json"),JSON.stringify({...stage,objects},null,1));
+}
+
+/** 🔐️ Reads a bounded content object only while its regular file identity stays fixed and its digest matches. */
+function landObjectV1(directory:string,hash:string,maximum:number):Uint8Array{
+ const folder=join(directory,"objects"),file=join(folder,hash),parent=lstatSync(folder),before=lstatSync(file);
+ if(!parent.isDirectory()||parent.isSymbolicLink()||!before.isFile()||before.isSymbolicLink()||before.size>maximum)throw Error("invalid stage object");
+ const fd=openSync(file,"r");
+ try{
+  const start=fstatSync(fd);
+  if(start.dev!==before.dev||start.ino!==before.ino||start.size!==before.size)throw Error("stage object changed");
+  const content=Buffer.alloc(start.size);let at=0;
+  while(at<content.length){const count=readSync(fd,content,at,content.length-at,at);if(!count)throw Error("stage object incomplete");at+=count;}
+  const end=fstatSync(fd),named=lstatSync(file),owner=lstatSync(folder);
+  if(end.dev!==start.dev||end.ino!==start.ino||end.size!==start.size||end.mtimeMs!==start.mtimeMs||named.dev!==start.dev||named.ino!==start.ino||owner.dev!==parent.dev||owner.ino!==parent.ino||landHashV1(content)!==hash)throw Error("stage object changed");
+  return content;
+ }finally{closeSync(fd);}
 }
 
 const treeFiles=(directory:string,found:string[]=[],prefix=""):string[]=>{
@@ -202,15 +231,22 @@
 
 /** 🧱️ Builds the changeset of a stage: every staged file whose content differs from its base is a write, every staged deletion a delete; unchanged files drop out. A new or changed path with a damaged name is refused, its deletion is not. */
 export function landChangesetV1(directory:string,limits:LandPolicyV1=rules):LandChangesetV1{
- const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,"tree"))),deletes=new Set(stage.deletes),entries:LandEntryV1[]=[],bytes=new Map<string,Uint8Array>();
+ const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,"tree"))),deletes=new Set(stage.deletes),objects=stage.objects??{},entries:LandEntryV1[]=[],bytes=new Map<string,Uint8Array>();
  let total=0;
- for(const path of [...new Set([...tree,...Object.keys(stage.bases),...deletes])].sort()){
+ if(stage.objects!==undefined&&tree.size)throw refuseLandV1("invalid","stage.invalid",{directory,details:"mixed stage representations"});
+ if(Object.keys(objects).length>limits.limits.maximumEntries)throw refuseLandV1("invalid","entries.too-many",{maximum:limits.limits.maximumEntries,count:Object.keys(objects).length});
+ for(const path of [...new Set([...tree,...Object.keys(stage.bases),...deletes,...Object.keys(objects)])].sort()){
   const area=landAreaOfV1(path,limits).area,base=stage.bases[path]??null;
-  if(path.length>limits.limits.maximumPathCharacters||path.split("/").some(segment=>segment===".."||limits.refusedSegments.includes(segment)))throw refuseLandV1("invalid","path.segment",{path});
+  if(path.length>limits.limits.maximumPathCharacters||isAbsolute(path)||path.includes("\\")||path.includes(":")||path.split("/").some(segment=>!segment||segment==="."||segment===".."||limits.refusedSegments.includes(segment)))throw refuseLandV1("invalid","path.segment",{path});
+  const object=Object.hasOwn(objects,path)?objects[path]:undefined;
+  if(object!==undefined&&(!Object.hasOwn(stage.bases,path)||tree.has(path)||deletes.has(path)))throw refuseLandV1("invalid","stage.invalid",{directory,details:"ambiguous stage object: "+path});
   if(deletes.has(path)){entries.push({path,op:"delete",base,after:null,area});continue;}
   const sound=():void=>{if(damagedNameV1(path))throw refuseLandV1("invalid","path.damaged",{path:escapedNameV1(path)});};
-  if(!tree.has(path)){sound();if(base!==null)throw refuseLandV1("invalid","tracked.missing",{path});continue;}
-  const content=landLiveBytesV1(join(directory,"tree",path)),after=landHashV1(content);
+  if(!tree.has(path)&&object===undefined){sound();if(base!==null)throw refuseLandV1("invalid","tracked.missing",{path});continue;}
+  let content:Uint8Array;
+  try{content=object===undefined?landLiveBytesV1(join(directory,"tree",path)):landObjectV1(directory,object,limits.limits.maximumBytes-total);}
+  catch(error){if(object===undefined)throw error;throw refuseLandV1("invalid","stage.invalid",{directory,details:"invalid stage object: "+path});}
+  const after=landHashV1(content);
   if(base!==null&&after===base)continue;
   sound();
   total+=content.length;entries.push({path,op:"write",base,after,area});bytes.set(path,content);
@@ -234,10 +270,35 @@
  return Object.freeze({stage:{version:1,id:"verify",lane:meta.lane,title:meta.title,bases,deletes:[]},entries:Object.freeze(entries),bytes});
 }
 
+/** 🧬️ The canonical identity of the complete set of source changesets in a closure. */
+export function landClosureIdentityV1(changesets:readonly LandChangesetV1[]):string{
+ const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
+ const rows=changesets.map(row=>[row.stage.id,[...row.entries].sort((a,b)=>compare(a.path,b.path)).map(entry=>[entry.path,entry.op,entry.base,entry.after])] as const).sort((a,b)=>compare(a[0],b[0]));
+ return landHashV1(new TextEncoder().encode(JSON.stringify(rows)));
+}
+
+/** 🧾️ Binds a prerequisite stage to its exact planned entries. */
+export function landStageReceiptV1(changeset:LandChangesetV1):string{
+ return landHashV1(new TextEncoder().encode(JSON.stringify([changeset.stage.id,changeset.stage.lane,changeset.stage.title,changeset.stage.closure??null,changeset.stage.after??[],changeset.stage.takesBack??[],changeset.stage.requires??{},changeset.entries])));
+}
+
+/** 🧱️ Binds every Cargo lock slice and its retained inputs as a single group. */
+export function landLockGroupIdentityV1(changesets:readonly LandChangesetV1[]):string{
+ const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
+ const sortedEntries=<T>(values:Readonly<Record<string,T>>)=>Object.entries(values).sort(([a],[b])=>compare(a,b));
+ const rows=[...changesets].sort((a,b)=>compare(a.stage.id,b.stage.id)).map(({stage,entries})=>[
+  stage.id,stage.lane,stage.title,stage.closure??null,[...stage.after??[]].sort(compare),sortedEntries(stage.requires??{}),
+  sortedEntries(stage.sourcePins??{}),stage.manifestInventory??null,
+  [...entries].sort((a,b)=>compare(a.path,b.path)).map(entry=>[entry.path,entry.op,entry.base,entry.after]),
+ ]);
+ return landHashV1(new TextEncoder().encode(JSON.stringify(["land-cargo-lock-group/v1",rows])));
+}
+
 /** 🔬️ Compares every staged base with the live tree and names each path that moved; with `tolerateLanded` a write whose live content already is the landed content (someone put the same bytes there while the gates ran) is not a problem, so the apply is idempotent. `held` overlays the outputs of the stages that land before this one (path to the hash they leave, `null` when they delete it): a base is then compared with that output instead of the live file, so a chain of stages that build on each other is stale only where it truly conflicts. */
 export function landBaseProblemsV1(root:string,changeset:LandChangesetV1,held:ReadonlyMap<string,string|null>=new Map(),tolerateLanded:boolean=false):readonly LandBaseProblemV1[]{
  const rows:LandBaseProblemV1[]=[];
  for(const entry of changeset.entries){
+  if(changeset.stage.objects!==undefined&&resolve(root,entry.path).length>rules.limits.maximumPathCharacters)throw refuseLandV1("invalid","path.long",{path:entry.path});
   const live:string|null=held.has(entry.path)?held.get(entry.path) as string|null:liveHash(root,entry.path);
   if(live===entry.base)continue;
   if(tolerateLanded&&entry.op==="write"&&live===entry.after)continue;
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json`

Current SHA-256 `28bb41900ecc1bbf0f255be649873d7cb80f26dae1192913e745049fc29afc21`; candidate SHA-256 `97a5a3547098a7f79bc53dcb3b2da2156a59808e03251aedaca9e914ea3feeee`.

```diff
--- current/🧬️schema/🔣️.json
+++ candidate/🧬️schema/🔣️.json
@@ -196,6 +196,21 @@
         "title": {"type": "string", "maxLength": 200},
         "bases": {"type": "object", "additionalProperties": {"oneOf": [{"$ref": "#/definitions/Sha"}, {"type": "null"}]}},
         "deletes": {"type": "array", "items": {"$ref": "#/definitions/Path"}},
+        "objects": {"description": "Staged write paths mapped to SHA-256 payloads under objects/<digest>.", "type": "object", "additionalProperties": {"$ref": "#/definitions/Sha"}},
+        "requires": {"description": "Exact changeset receipts for prerequisite stage ids.", "type": "object", "additionalProperties": {"$ref": "#/definitions/Sha"}},
+        "closure": {"description": "Identity of an all-or-nothing receipted stage closure.", "$ref": "#/definitions/Sha"},
+        "sourcePins": {"description": "Live source inputs required by a cumulative lock.", "type": "object", "additionalProperties": {"oneOf": [{"$ref": "#/definitions/Sha"}, {"type": "null"}]}},
+        "manifestInventory": {"description": "Digest of the sorted live Cargo manifest inventory.", "$ref": "#/definitions/Sha"},
+        "lockGroup": {
+          "description": "Complete atomic group of bounded Cargo lock stages.",
+          "type": "object",
+          "additionalProperties": false,
+          "required": ["count", "sha256"],
+          "properties": {
+            "count": {"type": "integer", "minimum": 2, "maximum": 32},
+            "sha256": {"$ref": "#/definitions/Sha"}
+          }
+        },
         "takesBack": {"description": "Paths this stage takes back on purpose from an earlier landing, each with its reason; the landing refuses every other one.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "reason"], "properties": {"path": {"$ref": "#/definitions/Path"}, "reason": {"type": "string", "minLength": 1, "maxLength": 300}}}},
         "after": {"description": "The ids of the stages of the same batch this stage needs landed before it: a batch lands them first whatever the listed order, judges the stage on the overlay that holds those stages, compares a base on a file one of them writes with its output instead of the live file, and leaves the stage out when one of them is left out.", "type": "array", "uniqueItems": true, "items": {"type": "string", "pattern": "^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$"}}
       }
```
