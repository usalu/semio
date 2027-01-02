/** 🧪️ The sizes agree with `du`; closed folders, links and other names of one file are treated as the policy says. */
import {execFileSync} from "node:child_process";
import {linkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {strict as assert} from "node:assert";
import {test} from "node:test";
import {folderSizesV1} from "./folder-sizes.mjs";
const policy={...JSON.parse(readFileSync(new URL("./policy.json",import.meta.url),"utf8")),minimumRowBytes:0,files:3};
const world=run=>{
 const home=realpathSync(mkdtempSync(join(process.env.SCRATCH??tmpdir(),"sizes-"))),tree=join(home,"Documents","semio");
 const put=(path,bytes)=>{const at=join(home,path);mkdirSync(join(at,".."),{recursive:true});writeFileSync(at,Buffer.alloc(bytes,7));return at;};
 try{
  const big=put(".rb/pg/target/debug/big.o",900000);put(".rb/pg/src/a.rs",5000);put("Documents/semio/target/x",300000);put("Documents/letter.txt",700000);put("Pictures/p.raw",800000);put("Library/Mail/m",600000);put("Library/Caches/tool/c",100000);put("Library/Caches/com.apple.Safari/s",400000);
  linkSync(big,join(home,".rb/pg/target/debug/second.o"));symlinkSync(join(home,"Pictures"),join(home,".rb/pictures"));
  run(home,tree);
 }finally{rmSync(home,{recursive:true,force:true});}
};
test("files below each folder add up as du counts them",()=>world((home,tree)=>{
 const result=folderSizesV1(home,tree,policy),row=result.folders.find(({path})=>path===join(home,".rb"));
 const list=execFileSync("/usr/bin/find",[join(home,".rb"),"-type","f","!","-name","second.o"],{encoding:"utf8"}).trim().split("\n");
 const oracle=list.reduce((sum,path)=>sum+Number(execFileSync("/usr/bin/du",["-k",path],{encoding:"utf8"}).split("\t")[0])*1024,0);
 assert.equal(row.bytes,oracle);assert.equal(row.files,2);assert.equal(result.complete,true);
}));
test("closed folders are never opened, no name from inside them is told",()=>world((home,tree)=>{
 const opened=[],result=folderSizesV1(home,tree,policy,{readdir:path=>{opened.push(path);return readdirSync(path);}}),text=JSON.stringify(result);
 for(const name of ["Pictures","Library/Mail","Library"])assert.ok(!opened.includes(join(home,name)),name);
 assert.ok(!opened.includes(join(home,"Documents")));
 for(const name of ["letter.txt","p.raw","Mail","Safari"])assert.ok(!text.includes(name),name);
 assert.ok(result.folders.some(({path})=>path===tree));
}));
test("the largest files come first and the count is bounded",()=>world((home,tree)=>{
 const {files}=folderSizesV1(home,tree,policy);
 assert.equal(files.length,3);assert.ok(files[0].bytes>=900000&&files[0].bytes>=files[1].bytes&&files[1].bytes>=files[2].bytes);
}));
test("the deadline ends the walk with what it has",()=>world((home,tree)=>{
 let now=0;const result=folderSizesV1(home,tree,{...policy,deadlineMilliseconds:5},{now:()=>now++});
 assert.equal(result.complete,false);assert.ok(result.entries<8);
}));
test("another disk is not entered",()=>world((home,tree)=>{
 const other=join(home,".rb"),result=folderSizesV1(home,tree,policy,{lstat:path=>{const info=lstatSync(path);if(path===other)info.dev+=1;return info;}});
 assert.ok(!result.folders.some(({path})=>path.startsWith(other)));
}));
test("the worktree comes first, then .rb; a walk cut short names what it did not finish",()=>world((home,tree)=>{
 mkdirSync(join(home,".aaa"));
 const order=[],all=folderSizesV1(home,tree,policy,{readdir:path=>{order.push(path);return readdirSync(path);}}),starts=order.filter(path=>[tree,join(home,".rb"),join(home,".aaa")].includes(path));
 assert.deepEqual(starts,[tree,join(home,".rb"),join(home,".aaa")]);assert.deepEqual(all.rest,[]);
 let left=5;const cut=folderSizesV1(home,tree,policy,{now:()=>left-->0?0:policy.deadlineMilliseconds});
 assert.ok(cut.folders.some(({path})=>path===tree));assert.ok(!cut.rest.includes(tree));assert.equal(cut.rest[0],join(home,".rb"));
}));
