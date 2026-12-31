"""🫥️ Builds `land-dry-stage`: `repo land checkout|delete --dry-run` answers as the real call and changes nothing in the stage folder, in the native and in the TypeScript program, held by the shared vectors. The command test comes from change-sets (`land-dry-command.test.ts.txt`). It changes native inputs: it lands only with the yes to native builds. Usage (under no-write-to-live.sh): python3 -I land-dry-stage.py"""
import copy,hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');N='land-dry-stage';S=H+N+'/';bases={}
D=os.path.dirname(os.path.abspath(__file__))+'/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.lexists(R+p),p;bases[p]=None;put(p,t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def twice(p,a,c):
    q=S+'tree/'+p;t=open(q,encoding='utf8').read();assert t.count(a)==2,(t.count(a),a);open(q,'w',encoding='utf8').write(t.replace(a,c))
edit(L+'🟦️.ts',
 ('Files already staged keep their edits and their first base. */','Files already staged keep their edits and their first base. `dry` answers the same and writes nothing. */'),
 ('cwd:string=process.cwd(),limits:LandPolicyV1=rules):Readonly<{stage:LandStageV1;rows:','cwd:string=process.cwd(),limits:LandPolicyV1=rules,dry=false):Readonly<{stage:LandStageV1;rows:'),
 ('if(stage.objects===undefined&&!existsSync(join(directory,"tree",path)))writeAtomic(','if(!dry&&stage.objects===undefined&&!existsSync(join(directory,"tree",path)))writeAtomic('),
 ('if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);','if(!dry&&!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);'),
 ('the base is remembered and the staged copy dropped. */','the base is remembered and the staged copy dropped. `dry` answers the same and writes and removes nothing. */'),
 ('export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules):','export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules,dry=false):'),
 ('if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);','if(!dry&&!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);'),
 ('  else rmSync(join(directory,"tree",path),{force:true});','  else if(!dry)rmSync(join(directory,"tree",path),{force:true});'))
twice(L+'🟦️.ts','\n writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));','\n if(!dry)writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));')
edit(L+'⌨️command/🟦️.ts',
 ('{lane,title:options.title??""},cwd,policy);','{lane,title:options.title??""},cwd,policy,options.dryRun);'),
 ('landDeleteV1(root,directory,rest.slice(1),cwd,policy);','landDeleteV1(root,directory,rest.slice(1),cwd,policy,options.dryRun);'),
 ('   lines.push(text("checkout.done",{count:rest.length-1,directory}));\n   write(options.json?JSON.stringify({version:1,directory,paths:rest.slice(1)},null,2)','   if(options.dryRun)lines.splice(0,lines.length,...rest.slice(1));\n   lines.push(text(options.dryRun?"checkout.dry":"checkout.done",{count:rest.length-1,directory}));\n   write(options.json?JSON.stringify({version:1,directory,paths:rest.slice(1),...options.dryRun?{dryRun:true}:{}},null,2)'))
p=L+'📖️texts/🔣️.json';t=open(R+p,encoding='utf8').read();k=t.index('"checkout.done"');ind=t[t.rindex('\n',0,k):k];e=t.index(ind+'}',k)+len(ind)
edit(p,(t[k:e+1],t[k:e+1]+','+ind+'"checkout.dry": {'+ind+'  "en": "Dry run: {count} path(s) would be staged in {directory}; nothing was written.",'+ind+'  "de": "Probelauf: {count} Pfad(e) würden in {directory} vorbereitet; nichts wurde geschrieben."'+ind+'}'));json.load(open(S+'tree/'+p,encoding='utf8'))
new(L+'🧪️tests/🫥️dry-stage/🔣️.json',json.dumps({"cases":[{"command":c,"path":"lib/"+f} for c,f in (("checkout","b.ts"),("checkout","a.ts"),("checkout","new.ts"),("delete","a.ts"),("delete","b.ts"))],"words":{"en":"nothing was written","de":"nichts wurde geschrieben"}},ensure_ascii=False,indent=1)+'\n')
new(L+'🧪️tests/🫥️dry-stage/🟦️.test.ts',open(D+'land-dry-command.test.ts.txt',encoding='utf8').read())
p=L+'🗃️staging/🧪️tests/cases.json';b=open(R+p,encoding='utf8').read();rows=json.loads(b)
sha=lambda s:hashlib.sha256(s.encode()).hexdigest();A,B='alpha\n','beta'
stage=lambda bs,ds:json.dumps({"version":1,"id":"stage-dir","lane":"agent","title":"Dry","bases":bs,"deletes":ds},ensure_ascii=False,indent=1)
said={"existing":("staged copy of {}","Arbeitskopie von {} angelegt"),"new":("new file {} (edit it in the staged tree)","neue Datei {} (im vorbereiteten Baum bearbeiten)")}
gone=next(s for r in rows for s in r['steps'] if s.get('key')=='land.base.gone');deleted=next(s for r in rows for s in r['steps'] if s['op']=='delete' and s['result']=='ok')
steps=[];state=[None,{},{}]
def step(op,paths,dry,after=None,refused=False):
    global state
    if after:state=after
    s={"op":op,"paths":paths}
    if dry:s["dry"]=True
    if op=='checkout':
        r=[{"path":q,"state":"new" if q=="new.ts" else "existing"} for q in paths];s.update(lane="agent",title="Dry",rows=r,result="ok",lines={l:[said[x["state"]][i].format(x["path"]) for x in r] for i,l in enumerate(("en","de"))})
    elif refused:s.update({k:gone[k] for k in ("result","key","values","messages")});assert gone["paths"]==paths
    else:s.update(result="ok",lines={l:[deleted["lines"][l][0].replace(deleted["paths"][0],q) for q in paths] for l in ("en","de")})
    s.update(stage=state[0],tree=state[1],base=state[2]);steps.append(copy.deepcopy(s))
step('checkout',['a/x.ts','new.ts'],True)
step('checkout',['a/x.ts'],False,[stage({"a/x.ts":sha(A)},[]),{"a/x.ts":A},{sha(A):A}])
step('checkout',['b.txt','a/x.ts'],True);step('delete',['a/x.ts','b.txt'],True);step('delete',['gone.ts'],True,refused=True)
step('delete',['a/x.ts'],False,[stage({"a/x.ts":sha(A)},["a/x.ts"]),{},{sha(A):A}])
step('checkout',['a/x.ts'],True)
rows.append({"name":"a dry run answers as the real call and changes nothing in the stage folder","files":{"a/x.ts":A,"b.txt":B},"steps":steps})
full=json.dumps(rows,ensure_ascii=False,indent=1);assert json.dumps(rows[:-1],ensure_ascii=False,indent=1)==b.rstrip('\n'),'the vectors are written in another form'
h=hashlib.sha256(b.encode()).hexdigest();bases[p]=h;open(S+'base/'+h,'w',encoding='utf8').write(b);put(p,full+b[len(b.rstrip('\n')):])
new(L+'🗃️staging/🧪️tests/🟦️.test.ts','''/** 🧪️ The TypeScript program stages, deletes and refuses exactly as the vectors shared with the native one say, dry runs included. @see ../⌨️command/🦀️.rs */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {landCheckoutV1,landDeleteV1} from "../../🟦️.ts";
import scenarios from "./cases.json" with {type:"json"};

type Step=Readonly<{op:string;paths:string[];dry?:boolean;lane?:string;title?:string;rows?:unknown[];result:string;messages?:Record<string,string>;stage:string|null;tree:Record<string,string>;base:Record<string,string>}>;
const content=(directory:string):Record<string,string>=>existsSync(directory)?Object.fromEntries((readdirSync(directory,{recursive:true}) as string[]).map(name=>join(directory,name)).filter(file=>statSync(file).isFile()).map(file=>[relative(directory,file).replaceAll("\\\\","/"),readFileSync(file,"utf8")])):{};

for(const scenario of scenarios)test(scenario.name,()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"land-vectors-"))),stage=join(root,"stage-dir");
 try{
  for(const [path,text] of Object.entries(scenario.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text as string);}
  for(const step of scenario.steps as unknown as Step[]){
   let rows:unknown[]|undefined,refusal:string|undefined;
   try{if(step.op==="checkout")rows=[...landCheckoutV1(root,stage,step.paths,{lane:step.lane??"",title:step.title??""},root,undefined,step.dry===true).rows];else landDeleteV1(root,stage,step.paths,root,undefined,step.dry===true);}catch(error){refusal=(error as Error).message;}
   const at=step.op+" "+step.paths[0]!.slice(0,40);
   expect(refusal===undefined?"ok":"refused",at+": "+(refusal??"")).toBe(step.result);
   if(rows!==undefined)expect(rows,at).toEqual(step.rows!);
   expect(existsSync(join(stage,"stage.json"))?readFileSync(join(stage,"stage.json"),"utf8"):null,at).toBe(step.stage);
   expect([content(join(stage,"tree")),content(join(stage,"base"))],at).toEqual([step.tree,step.base]);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
''')
edit(L+'🗃️staging/⌨️command/🦀️.rs',
 ('struct Options { words: Vec<String>, json: bool,','struct Options { words: Vec<String>, json: bool, dry: bool,'),
 ('Options { words: Vec::new(), json: false,','Options { words: Vec::new(), json: false, dry: false,'),
 ('            found.json |= name == "--json";\n','            found.json |= name == "--json";\n            found.dry |= name == "--dry-run";\n'),
 ('fn checkout(root: &Path, directory: &Path, paths: &[String], lane: &str, title: &str, cwd: &Path)','/// 📥️ Stages live files and remembers their hashes; `dry` answers the same and writes nothing.\nfn checkout(root: &Path, directory: &Path, paths: &[String], lane: &str, title: &str, cwd: &Path, dry: bool)'),
 ('            if !directory.join("tree").join(&path).exists() {','            if !dry && !directory.join("tree").join(&path).exists() {'),
 ('fn delete(root: &Path, directory: &Path, paths: &[String], cwd: &Path)','/// 🗑️ Stages deletions and drops the staged copies; `dry` answers the same, writes and removes nothing.\nfn delete(root: &Path, directory: &Path, paths: &[String], cwd: &Path, dry: bool)'),
 ('        let _ = fs::remove_file(directory.join("tree").join(&path));','        if !dry { let _ = fs::remove_file(directory.join("tree").join(&path)); }'),
 ('    stage.deletes.retain(|path| !named.contains(path));\n    write_stage(directory, &stage).map_err(failed)?;\n    Ok(rows)','    stage.deletes.retain(|path| !named.contains(path));\n    if !dry { write_stage(directory, &stage).map_err(failed)?; }\n    Ok(rows)'),
 ('    stage.deletes.sort();\n    write_stage(directory, &stage).map_err(failed)','    stage.deletes.sort();\n    if dry { return Ok(()); }\n    write_stage(directory, &stage).map_err(failed)'),
 ('struct Receipt<\'a> { version: u8, directory: &\'a str, paths: &\'a [String] }','struct Receipt<\'a> { version: u8, directory: &\'a str, paths: &\'a [String], #[serde(rename = "dryRun", skip_serializing_if = "std::ops::Not::not")] dry: bool }'),
 ('parsed.title.as_deref().unwrap_or(""), &cwd)?','parsed.title.as_deref().unwrap_or(""), &cwd, parsed.dry)?'),
 ('delete(root, &directory, paths, &cwd)?;','delete(root, &directory, paths, &cwd, parsed.dry)?;'),
 ('    lines.push(text(language, "checkout.done",','    if parsed.dry { lines = paths.to_vec(); }\n    lines.push(text(language, if parsed.dry { "checkout.dry" } else { "checkout.done" },'),
 ('&Receipt { version: 1, directory: &shown, paths }','&Receipt { version: 1, directory: &shown, paths, dry: parsed.dry }'),
 ('            for step in scenario["steps"].as_array().unwrap() {\n','            for step in scenario["steps"].as_array().unwrap() {\n                let dry = step["dry"] == true;\n'),
 ('step["title"].as_str().unwrap(), &root)','step["title"].as_str().unwrap(), &root, dry)'),
 ('delete(&root, &stage, &paths, &root).map','delete(&root, &stage, &paths, &root, dry).map'),
 ('        assert_eq!(words(&["land", "status"]).0, None);','        let dry = |args: &[&str]| options(&args.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>()).dry;\n        assert!(dry(&["land", "delete", "stage", "a.ts", "--dry-run"]) && !dry(&["land", "delete", "stage", "--", "--dry-run"]));\n        for language in ["en", "de"] { assert!(!text(language, "checkout.dry", &[("count", "1".into()), ("directory", "x".into())]).contains(\'{\')); }\n        assert_eq!(words(&["land", "status"]).0, None);'))
q=S+'tree/'+L+'🗃️staging/⌨️command/🦀️.rs';t=open(q,encoding='utf8').read();a=' if !directory.join("base").join(&sha).exists()';assert t.count(a)==2;open(q,'w',encoding='utf8').write(t.replace(a,' if !dry && !directory.join("base").join(&sha).exists()'))
json.dump({"version":1,"id":"land-dry","lane":"agent","title":"A dry run of repo land checkout and delete changes nothing in the stage folder","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files, longest path',max(len(R+p) for p in bases))
