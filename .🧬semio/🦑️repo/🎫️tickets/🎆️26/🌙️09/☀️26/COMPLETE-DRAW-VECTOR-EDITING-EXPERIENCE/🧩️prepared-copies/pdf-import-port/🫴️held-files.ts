/** 🧪️ The shell's held files over the cases shared with the manifest's `HeldFiles`. */
import {describe,expect,test} from "bun:test";
import law from "../../../../../../../../../🔨️modules/🛂️manifest/🧫️fixtures/🫴️held-files/🔣️.json";
import {HeldFilesV1,HELD_FILE_MILLISECONDS} from "../🟦️.ts";

describe("held files",()=>{
  for(const row of law.cases as {id:string;steps:any[][]}[]){
    test(row.id,()=>{
      const held=new HeldFilesV1<string>();
      expect(law.milliseconds).toBe(HELD_FILE_MILLISECONDS);
      for(const [op,a,b,c,d] of row.steps){
        if(op==="hold")expect(held.hold(a,b,c)).toBe(d);
        else if(op==="take")expect(held.take(a,b)??null).toBe(c);
        else if(op==="release")held.release(a);
        else held.close(a);
      }
    });
  }
});
