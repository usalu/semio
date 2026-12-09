import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landLiveBytesV1,landLiveTextV1} from "../🟦️.ts";

test("the live readers answer the bytes and the text on disk and throw ENOENT like readFileSync",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-live-read-")),file=join(directory,"a.txt");
 try{
  writeFileSync(file,"héllo");
  expect(landLiveTextV1(file)).toBe("héllo");
  expect(Buffer.from(landLiveBytesV1(file)).equals(Buffer.from("héllo"))).toBe(true);
  writeFileSync(file,"");
  expect(landLiveBytesV1(file).length).toBe(0);
  expect(()=>landLiveTextV1(join(directory,"missing"))).toThrow(/enoent/iu);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
