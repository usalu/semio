"""📁️ Builds `copies-have-their-own-nx-folder-stage`: a test copy gets a `.nx` folder of its own that holds only the link to the installed Nx, instead of a link to live's whole `.nx`. Usage (under no-write-to-live.sh): python3 -I nx-folder-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');N='copies-have-their-own-nx-folder-stage';S=H+N+'/';bases={}
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
p=L+'🪟️overlay/🔗️nx-installation/🔣️.json';bases[p]=None
put(p,json.dumps({"description":"Of a linked root folder, the only children a copy holds, as links in a folder of its own: what is written beside them stays in the copy. Apart from ../../🔣️.json because native programs embed that file.","only":{".nx":["installation"]}},ensure_ascii=False,indent=2)+'\n')
first=next(l for l in open(R+L+'🪟️overlay/🟦️.ts',encoding='utf8').read().split('\n') if l.startswith('import '))
edit(L+'🪟️overlay/🟦️.ts',(first+'\n','import ownFolders from "./🔗️nx-installation/🔣️.json" with {type:"json"};\n'+first+'\n'),(' for(const name of limits.overlay.links)if(existsSync(join(root,name))&&(name==="node_modules"',' const only:Readonly<Record<string,readonly string[]>>=ownFolders.only;\n for(const name of limits.overlay.links)if(existsSync(join(root,name))&&(name==="node_modules"'),('  else if(limits.overlay.rustRoots.includes(name)&&statSync(join(root,name)).isDirectory())await landLinkRustRootV1','  else if(only[name]!==undefined){mkdirSync(join(overlay,name),{recursive:true});for(const child of only[name]!)if(existsSync(join(root,name,child)))landSymlinkV1(realpathSync(join(root,name,child)),join(overlay,name,child),"junction");}\n  else if(limits.overlay.rustRoots.includes(name)&&statSync(join(root,name)).isDirectory())await landLinkRustRootV1'))
edit(L+'🪟️overlay/🔗️nx-installation/🧪️tests/🟦️.ts',
 ('import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";','import {existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";'),
 ('a lane linked from the live tree holds the live `.nx` link to the Nx tooling image,','a lane linked from the live tree holds a `.nx` folder of its own with the live link to the Nx tooling image,'),
 ('\ntest("the land links and the snapshot cut both name','''
test("what is written into the .nx folder of a lane never reaches the live one, and nothing else of it is in the lane",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"nx-own-")));scratches.push(base);
 const live=join(base,"live"),lane=join(base,"lane"),data=join(live,".nx","workspace-data");
 put(join(base,fixture.installation,fixture.entry),"tooling");put(join(live,"package.json"),"{}");put(join(data,"graph.json"),"live");symlinkSync(join(base,fixture.installation),join(live,".nx","installation"));mkdirSync(lane);
 await landLinkWorkspaceV1(live,lane,undefined,undefined,{...policy,overlay:{...policy.overlay,links:[".nx"]}} as never);
 expect(readdirSync(join(lane,".nx"))).toEqual(["installation"]);
 put(join(lane,".nx","workspace-data","graph.json"),"lane");writeFileSync(join(lane,".nx","new"),"lane");
 expect([await Bun.file(join(data,"graph.json")).text(),existsSync(join(live,".nx","new")),readdirSync(join(live,".nx")).sort()]).toEqual(["live",false,["installation","workspace-data"]]);
 rmSync(join(lane,".nx"),{recursive:true,force:true});expect(existsSync(join(live,".nx","installation","package.json"))||existsSync(join(live,".nx","installation"))).toBe(true);
});

test("the land links and the snapshot cut both name'''))
json.dump({"version":1,"id":N,"lane":"agent","title":"A test copy has a .nx folder of its own","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
