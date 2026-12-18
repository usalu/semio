import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotLinkLaneV1,snapshotLinkedSuffixV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-linked-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const generation=(directory:string,name:string,packages:readonly string[])=>{const node=join(directory,name,"node_modules");mkdirSync(node,{recursive:true});for(const item of packages)put(join(node,item,"index.js"),item);return node;};
const world=(directory:string)=>{
 const root=join(directory,"live"),lane=join(directory,"lane");
 put(join(root,"app/index.ts"),"a");put(join(lane,"app/index.ts"),"a");
 symlinkSync(generation(directory,"g1",["one","two"]),join(root,"node_modules"),"junction");
 return {root,lane,folders:["","app"]};
};
const identity=(path:string)=>{const info=statSync(path,{bigint:true});return info.ino+":"+info.mtimeNs;};

test("a lane is bound once: the next link of the same facts neither rebuilds its dependencies nor rewrites its stamp, and any moved fact binds it again",scratch(async directory=>{
 const w=world(directory),stamp=w.lane+snapshotLinkedSuffixV1;
 await snapshotLinkLaneV1(w.root,w.lane,w.folders);
 const bound=identity(join(w.lane,"node_modules")),saved=identity(stamp);
 expect(readFileSync(join(w.lane,"node_modules/one/index.js"),"utf8")).toBe("one");
 await Bun.sleep(20);
 await snapshotLinkLaneV1(w.root,w.lane,w.folders);
 expect([identity(join(w.lane,"node_modules")),identity(stamp)]).toEqual([bound,saved]);
 rmSync(join(w.root,"node_modules"));symlinkSync(generation(directory,"g2",["three"]),join(w.root,"node_modules"),"junction");
 await snapshotLinkLaneV1(w.root,w.lane,w.folders);
 expect(identity(join(w.lane,"node_modules"))).not.toBe(bound);
 expect(lstatSync(join(w.lane,"node_modules/three")).isSymbolicLink()||lstatSync(join(w.lane,"node_modules/three")).isDirectory()).toBe(true);
 expect(()=>lstatSync(join(w.lane,"node_modules/one"))).toThrow();
 const again=identity(join(w.lane,"node_modules"));
 rmSync(join(w.lane,"node_modules"),{recursive:true});
 await snapshotLinkLaneV1(w.root,w.lane,w.folders);
 expect(identity(join(w.lane,"node_modules"))).not.toBe(again);
 expect(readFileSync(join(w.lane,"node_modules/three/index.js"),"utf8")).toBe("three");
}));

test("a lane without folders to bind is linked as before and leaves no stamp",scratch(async directory=>{
 const w=world(directory);
 await snapshotLinkLaneV1(w.root,w.lane);
 expect(()=>statSync(w.lane+snapshotLinkedSuffixV1)).toThrow();
 expect(readFileSync(join(w.lane,"node_modules/two/index.js"),"utf8")).toBe("two");
}));
