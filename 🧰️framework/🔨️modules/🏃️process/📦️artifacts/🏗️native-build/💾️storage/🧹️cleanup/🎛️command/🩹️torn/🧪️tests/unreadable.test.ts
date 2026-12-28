/** 🧪️ Law: a receiver whose receipt cannot be read is not torn; the failure is thrown and nothing is moved. */
import {expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {observeNativeTornReceiverV1} from "../🟦️.ts";

test.skipIf(process.platform==="win32")("an unreadable receipt is thrown, a malformed one is invalid",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"unreadable-receipt-"))),receipt=join(directory,"image.json"),image=join(directory,"fixed.dmg"),root=join(directory,"m");
 const observe=()=>observeNativeTornReceiverV1({directory,image,receipt,root,exclusive:true,validate:()=>true,attached:()=>false});
 try{
  mkdirSync(root);writeFileSync(image,"backing");writeFileSync(receipt,"{");
  expect(observe().receipt).toBe("invalid");
  writeFileSync(receipt,"{}");chmodSync(receipt,0);
  expect(observe).toThrow("EACCES");
  expect(existsSync(image)&&existsSync(receipt)).toBe(true);
 }finally{chmodSync(receipt,0o600);rmSync(directory,{recursive:true,force:true});}
});
