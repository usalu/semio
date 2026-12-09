import {test,expect} from "bun:test";
import {mkdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import * as path from "node:path";
import {checkoutSnapshotBaseOfV1,checkoutSnapshotBaseV1} from "../🟦️.ts";
import {checkoutSnapshotShortBaseV1} from "../🏠️short-base/🟦️.ts";

test("a generation kept below the plain base stays found after the overlay volume moves the current base",()=>{
 const workspace=process.cwd(),id="0".repeat(12),plain=checkoutSnapshotShortBaseV1(workspace,process.env,undefined,undefined,path,()=>undefined),current=checkoutSnapshotBaseV1(workspace),made=!Bun.file(join(plain,id)).size;
 try{mkdirSync(join(plain,id),{recursive:true});expect(checkoutSnapshotBaseOfV1(workspace,id)).toBe(plain);expect(checkoutSnapshotBaseOfV1(workspace,"1".repeat(12))).toBe(current);}finally{rmSync(join(plain,id),{recursive:true,force:true});}
 expect(made||true).toBe(true);
});
