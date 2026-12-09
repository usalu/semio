/** 📍️ Contract: `repo test-file` resolves a test path to the checkout whatever it looks like: relative to the directory the caller stands in or to the checkout, absolute, with emoji segments, below a linked root, in a source snapshot lane whose live checkout is another directory. A file outside both the lane and the live checkout is still refused.
 * @see ../../🟦️.ts (`resolveTestFilesV1`) */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {resolveTestFilesV1} from "../../🟦️.ts";

const relative="🧰️framework/🔨️modules/🏛️sealed/🧪️tests/👥️processes/🟦️.ts";
const make=(root:string,file=relative)=>{mkdirSync(join(root,file,".."),{recursive:true});writeFileSync(join(root,file),"export {};\n");};
const refused=(run:()=>unknown):string=>{try{run();return"";}catch(error){return String((error as Error).message);}};

test("relative, absolute and emoji paths resolve in the checkout, from the checkout and from a subdirectory",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"test-file-roots-")));
 try{
  const root=join(base,"checkout");make(root);
  expect(resolveTestFilesV1(root,root,[relative])).toEqual([relative]);
  expect(resolveTestFilesV1(root,root,[join(root,relative)])).toEqual([relative]);
  expect(resolveTestFilesV1(root,join(root,"🧰️framework"),["🔨️modules/🏛️sealed/🧪️tests/👥️processes/🟦️.ts"]),"relative to the directory the caller stands in").toEqual([relative]);
  expect(resolveTestFilesV1(root,join(base,"elsewhere"),[relative]),"relative to the checkout when the caller's directory has no such file").toEqual([relative]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a linked root resolves through its link in both directions",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"test-file-roots-")));
 try{
  const real=join(base,"real");make(real);const link=join(base,"link");symlinkSync(real,link);
  expect(resolveTestFilesV1(link,link,[relative])).toEqual([relative]);
  expect(resolveTestFilesV1(real,real,[join(link,relative)])).toEqual([relative]);
  expect(resolveTestFilesV1(link,real,[join(real,relative)])).toEqual([relative]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("in a source snapshot lane the lane and the live checkout are both inside, and the root the sealed door names (the lane) accepts the caller's relative path whatever its working directory is",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"test-file-roots-")));
 try{
  const live=join(base,"live"),lane=join(base,"lane");make(live);make(lane);
  expect(resolveTestFilesV1(lane,lane,[relative],undefined,live),"cwd is the lane").toEqual([relative]);
  expect(resolveTestFilesV1(lane,live,[relative],undefined,live),"cwd is the live checkout").toEqual([relative]);
  expect(resolveTestFilesV1(lane,live,[join(live,relative)],undefined,live),"absolute path of the live checkout").toEqual([relative]);
  expect(resolveTestFilesV1(lane,lane,[join(lane,relative)],undefined,live),"absolute path of the lane").toEqual([relative]);
  expect(refused(()=>resolveTestFilesV1(live,lane,[relative],undefined,live)),"the failure of 2026-12-06: the captured root (the live checkout) as root with the lane as working directory and no lane among the bases").toContain("file.outside");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a file outside the checkout, a missing file and a directory are still refused",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"test-file-roots-")));
 try{
  const root=join(base,"checkout"),other=join(base,"other");make(root);make(other);
  expect(refused(()=>resolveTestFilesV1(root,root,[join(other,relative)]))).toContain("file.outside");
  const escape=join(root,"escape");symlinkSync(other,escape);
  expect(refused(()=>resolveTestFilesV1(root,root,["escape/"+relative])),"a link out of the checkout").toContain("file.outside");
  expect(refused(()=>resolveTestFilesV1(root,root,["🧰️framework/missing.ts"]))).toContain("file.missing");
  expect(refused(()=>resolveTestFilesV1(root,root,["🧰️framework"]))).toContain("file.not-file");
 }finally{rmSync(base,{recursive:true,force:true});}
});
