/** 🖼️ Contract: the backing images that the cache opener places below the short roots of the account (`~/.sr/<hash>`, `~/.l/<hash>/x/<name>`, compiler volumes of the launcher cache) are found by their layout (`find` is the third-party oracle) and retired under the rules of every build image: a repository owned name, a young image and a mounted volume with a holder stay, an idle one is removed with its whole partition folder.
 * @see ../🟨️.mjs meshPlacedImagesV1
 * @see ../🟨️.mjs meshRetireImagesV1 */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{meshPlacedImagesV1,meshRetireImagesV1}from"../🟨️.mjs";

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const layout=["home/.sr/aaaa/fixed.dmg","home/.sr/bbbb/fixed.dmg","home/.l/3f08/x/p-16c1dec9/fixed.dmg","home/.l/3f08/x/q/fixed.dmg","home/cache/state/h1/rust-substrate/compiler-volume/r/fixed.dmg"];
const build=()=>{
 const root=mkdtempSync(join(tmpdir(),"placed-"));scratch.push(root);
 for(const rel of layout){const path=join(root,rel);mkdirSync(join(dirname(path),"m"),{recursive:true});writeFileSync(path,Buffer.alloc(8192,3));writeFileSync(join(dirname(path),"custody.json"),"{}");}
 mkdirSync(join(root,"home",".sr","cccc"),{recursive:true});writeFileSync(join(root,"home",".sr","cccc","note.txt"),"x");
 writeFileSync(join(root,"home",".sr","stray.dmg"),"x");
 return root;
};
const age=(path:string,minutes:number)=>{const time=(Date.now()-minutes*60_000)/1000;utimesSync(path,time,time);};

test("the placed images are exactly what find reports under the three placements",()=>{
 const root=build(),home=join(root,"home"),found=meshPlacedImagesV1(home,join(home,"cache"));
 const oracle=spawnSync("find",[join(home,".sr"),join(home,".l"),join(home,"cache","state"),"-name","fixed.dmg","-type","f"],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).sort();
 expect(found).toEqual(oracle);
 expect(found.length).toBe(layout.length);
 expect(meshPlacedImagesV1(join(root,"nothing"),join(root,"nothing"))).toEqual([]);
});

test("an idle placed image is removed with its partition folder, and a repository owned name, a young image and a held volume stay",()=>{
 const root=build(),home=join(root,"home"),directory=join(root,"mesh");mkdirSync(directory);
 const images=meshPlacedImagesV1(home,join(home,"cache"));
 for(const image of images)age(image,24*60);
 age(join(home,".sr","bbbb","fixed.dmg"),1);
 const holderMount=join(home,".l","3f08","x","q","m");
 const ports={free:()=>0,mounted:(mount:string)=>mount===holderMount,mountsOf:(image:string)=>image.includes(`${join("x","q")}`)?[holderMount]:[],open:()=>[4242],nested:()=>[],detach:()=>true,cancelled:()=>false,spent:()=>false};
 const rows=meshRetireImagesV1(directory,{name:"placed-images",roots:images},0,Date.now(),Date.now()+60_000,ports);
 const states=Object.fromEntries(rows.map(row=>[row.name,row.state]));
 expect(states).toEqual({aaaa:"removed",bbbb:"quiet","p-16c1dec9":"held",q:"held",r:"removed"});
 expect(existsSync(join(home,".sr","aaaa"))).toBe(false);
 expect(existsSync(join(home,"cache","state","h1","rust-substrate","compiler-volume","r"))).toBe(false);
 for(const kept of [join(home,".sr","bbbb","fixed.dmg"),join(home,".l","3f08","x","p-16c1dec9","fixed.dmg"),join(home,".l","3f08","x","q","fixed.dmg"),join(home,".sr","stray.dmg")])expect(existsSync(kept),kept).toBe(true);
 expect(rows.find(row=>row.name==="q")!.notice.en).toContain("4242");
});
