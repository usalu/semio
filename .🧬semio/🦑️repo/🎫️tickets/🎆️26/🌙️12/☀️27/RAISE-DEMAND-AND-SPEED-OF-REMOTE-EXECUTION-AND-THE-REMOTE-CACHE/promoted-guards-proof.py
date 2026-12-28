"""🛡️ Proves on scratch partitions that the code of the promoted commands, taken from their own content store and not from the live sources, refuses to move or delete a partition in use. Usage, from the checkout root: python3 -I promoted-guards-proof.py <new empty scratch folder> <bun> [--previous]; with --previous it takes the snapshots before the current ones as a control that is expected to move content."""
import hashlib,json,os,re,subprocess,sys,time
scratch,bun=sys.argv[1:3];previous="--previous" in sys.argv;root=os.getcwd();store=".🧬semio/🦑️repo/⚡️cache/implementation/";P="🧰️framework/🔨️modules/🏃️process/";C=P+"📦️artifacts/🏗️native-build/💾️storage/"
starts=[P+"🏗️build/🏠️machine-state/🟦️.ts",C+"🧱️fixed/🌱️birth/🟦️.ts",C+"🧹️cleanup/🎛️command/🩹️torn/🟦️.ts",C+"🧹️cleanup/🎛️command/🐚️shell/🟦️.ts"]
environment={k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_","REPO_","NX_"))}
scenario=r'''
import {spawn} from "node:child_process";import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,utimesSync,writeFileSync} from "node:fs";import {join} from "node:path";
const [tree,base]=process.argv.slice(2),P=join(tree,"🧰️framework/🔨️modules/🏃️process"),C=join(P,"📦️artifacts/🏗️native-build/💾️storage");
const {machinePathV1}=await import(join(P,"🏗️build/🏠️machine-state/🟦️.ts")),{quarantineNativeFixedStrayRootV1}=await import(join(C,"🧱️fixed/🌱️birth/🟦️.ts")),{retireNativeTornReceiverV1}=await import(join(C,"🧹️cleanup/🎛️command/🩹️torn/🟦️.ts"));
const old=(path:string)=>{const at=new Date(Date.now()-86400000);utimesSync(path,at,at);};
const run=async(name:string,held:boolean,fresh:boolean,act:(checkout:string,directory:string)=>unknown,image=false)=>{
 const checkout=mkdtempSync(join(realpathSync(base),"w-")),directory=join(checkout,".cache/b/r"),file=join(directory,"m/u/e/entry.json");mkdirSync(join(directory,"m/u/e"),{recursive:true});writeFileSync(file,"content");if(image){writeFileSync(join(directory,"fixed.dmg"),"image");old(join(directory,"fixed.dmg"));}
 if(!fresh)old(file);
 const holder=held?spawn(process.execPath,["-e","const f=require('node:fs').openSync(process.argv[1],'r');process.stdout.write('open');setInterval(()=>f,1000)",file],{stdio:["ignore","pipe","inherit"]}):undefined;
 if(holder)await new Promise(done=>holder.stdout!.once("data",done));
 let answer="returned";try{const value=act(checkout,directory);answer="returned "+JSON.stringify(value)?.slice(0,120);}catch(error){answer="refused "+String((error as {code?:unknown}).code??"")+": "+String((error as Error).message).split(" / ")[0]!.slice(0,230);}
 const stays=existsSync(file)&&readFileSync(file,"utf8")==="content";holder?.kill("SIGTERM");
 console.log(JSON.stringify({name,held,fresh,stays,answer:answer.replaceAll(checkout,"<w>"),siblings:readdirSync(join(checkout,".cache/b"))}));
};
const nx=(checkout:string)=>machinePathV1(checkout,".cache","b","r","m","nx","artifacts"),stray=(_:string,directory:string)=>quarantineNativeFixedStrayRootV1(directory,join(directory,"m"),false),torn=(_:string,directory:string)=>retireNativeTornReceiverV1(directory,join(directory,"m"));
await run("nx path, held",true,false,nx);await run("nx path, written just now",false,true,nx);await run("nx path, quiet",false,false,nx);
await run("stray root, held",true,false,stray);await run("stray root, written just now",false,true,stray);
await run("torn receiver, held",true,false,torn,true);await run("torn receiver, written just now",false,true,torn,true);await run("torn receiver with image, quiet",false,false,torn,true);
'''
open(scratch+"/scenario.ts","w",encoding="utf8").write(scenario);good=True;seen={}
for name in sorted(os.listdir(store)):
    if not re.fullmatch("[0-9a-f]{16}",name) or not os.path.exists(store+name+"/current.json"):continue
    current=json.load(open(store+name+"/current.json"));digest=current["previous"] if previous else current["digest"]
    if isinstance(digest,list):digest=digest[0] if digest else None
    if isinstance(digest,dict):digest=digest.get("digest")
    manifest=store+name+"/"+str(digest)+".json";entry=current["entry"].split("⌨️command/")[-1]
    if not os.path.exists(manifest):print("--",entry,"no such snapshot");continue
    files={row["path"]:row for row in json.load(open(manifest))["files"]}
    if any(start not in files for start in starts):print("--",entry,"does not hold the movers:",[s.split("/")[-2] for s in starts if s not in files]);continue
    closure,queue=set(),list(starts)
    while queue:
        path=queue.pop()
        if path in closure or path not in files:continue
        closure.add(path);queue+=[target for target in files[path].get("imports",{}).values() if target in files]
    identity=hashlib.sha256("".join(sorted(p+files[p]["sha256"] for p in closure)).encode()).hexdigest()[:12]
    if identity not in seen:
        tree=f"{scratch}/{identity}";os.makedirs(tree+"/base")
        for path in closure:
            sha=files[path]["sha256"];data=open(f"{store}contents/{sha[:2]}/{sha}","rb").read();assert hashlib.sha256(data).hexdigest()==sha,path
            os.makedirs(os.path.dirname(f"{tree}/{path}"),exist_ok=True);open(f"{tree}/{path}","wb").write(data)
        os.symlink(root+"/node_modules",tree+"/node_modules")
        ran=subprocess.run([bun,"run",scratch+"/scenario.ts",tree,tree+"/base"],capture_output=True,text=True,timeout=240,env=environment,cwd=scratch);seen[identity]=[json.loads(line) for line in ran.stdout.split("\n") if line.startswith("{")]
        if len(seen[identity])!=8:print("scenario incomplete",ran.returncode,ran.stderr[-1500:])
        print("code",identity,len(closure),"files from the content store");[print("  ","stays" if row["stays"] else "MOVED","|",row["name"],"|",row["answer"],"|",row["siblings"]) for row in seen[identity]]
    rows=seen[identity];kept=len(rows)==8 and all(row["stays"] and row["answer"].startswith("refused") for row in rows if row["held"] or row["fresh"]);good=good and kept
    print("ok " if kept else "BAD",time.strftime("%H:%M:%S"),entry,"code",identity,"promoted",time.strftime("%H:%M:%S",time.localtime(current["promotedAtMs"]/1000)))
print("ALL REFUSE" if good and seen else "NOT ALL REFUSE")
