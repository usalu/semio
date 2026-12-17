/** 🧷️ Contract of the stale image receipt: an `image.json` whose `ino` names no file of the partition directory is an absent image, so a deleted or wiped backing never blocks the birth of a new one.
 * @see ../../🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {imageReceiptStaleV1,readImageReceiptBytesV1} from "../../🟦️.ts";

let base="";
beforeAll(()=>{base=mkdtempSync(join(tmpdir(),"stale-receipt-"));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

const MiB=1048576,receipt=(directory:string,ino:number)=>writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,ino,maximumPhysicalBytes:64*MiB}));

test("a receipt whose backing file is gone reads as missing, and as its size while the file lives",()=>{
 if(process.platform==="win32")return;
 const directory=mkdtempSync(join(base,"p-"));
 writeFileSync(join(directory,"fixed.dmg"),"x");mkdirSync(join(directory,"m"));
 receipt(directory,lstatSync(join(directory,"fixed.dmg")).ino);
 expect(readImageReceiptBytesV1(directory)).toBe(64*MiB);
 rmSync(join(directory,"fixed.dmg"));
 expect(readImageReceiptBytesV1(directory)).toBe("missing");
});

test("a receipt of a replaced backing (another inode) is stale, a receipt without identity is not judged",()=>{
 if(process.platform==="win32")return;
 const directory=mkdtempSync(join(base,"p-"));
 writeFileSync(join(directory,"fixed.dmg"),"x");
 const ino=lstatSync(join(directory,"fixed.dmg")).ino;
 expect(imageReceiptStaleV1(directory,{ino:ino+1})).toBe(true);
 expect(imageReceiptStaleV1(directory,{ino})).toBe(false);
 expect(imageReceiptStaleV1(directory,{})).toBe(false);
});
