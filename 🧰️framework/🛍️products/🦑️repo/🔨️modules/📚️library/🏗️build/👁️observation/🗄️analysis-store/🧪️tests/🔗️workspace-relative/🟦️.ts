/** 🔗️ Contract: a file of the workspace is named below the workspace whichever spelling of the root (a link or its target) the caller and the import resolution used; a file elsewhere stays outside.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {analysisStoreKeyV1,workspaceRelativeV1} from "../../🟨️.mjs";

test("a link spelling and its target spelling name the same file below the workspace",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"ws-rel-")));
 try{
  const real=join(base,"real"),link=join(base,"link"),outside=join(base,"outside.ts");
  mkdirSync(join(real,"a"),{recursive:true});writeFileSync(join(real,"a","x.ts"),"");writeFileSync(outside,"");symlinkSync(real,link);
  expect(workspaceRelativeV1(real,join(real,"a","x.ts"))).toBe("a/x.ts");
  expect(workspaceRelativeV1(real,join(link,"a","x.ts"))).toBe("a/x.ts");
  expect(workspaceRelativeV1(link,join(real,"a","x.ts"))).toBe("a/x.ts");
  expect(workspaceRelativeV1(link,outside).startsWith("..")).toBe(true);
  expect(workspaceRelativeV1(real,join(real,"missing","y.ts"))).toBe("missing/y.ts");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the store key of a source is the same under either spelling of the workspace root, and none for a file outside",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"ws-key-")));
 try{
  const real=join(base,"real"),link=join(base,"link"),outside=join(base,"outside.ts");
  mkdirSync(join(real,"a"),{recursive:true});writeFileSync(join(real,"a","x.ts"),"");writeFileSync(outside,"");symlinkSync(real,link);
  const sha="a".repeat(64),key=(root:string,file:string)=>analysisStoreKeyV1(root,"provider","1",file,sha,1<<20);
  expect(key(real,join(real,"a","x.ts"))).toMatch(/^[0-9a-f]{64}$/);
  expect(key(link,join(real,"a","x.ts"))).toBe(key(real,join(real,"a","x.ts")));
  expect(key(real,join(link,"a","x.ts"))).toBe(key(real,join(real,"a","x.ts")));
  expect(key(real,outside)).toBeUndefined();
 }finally{rmSync(base,{recursive:true,force:true});}
});
