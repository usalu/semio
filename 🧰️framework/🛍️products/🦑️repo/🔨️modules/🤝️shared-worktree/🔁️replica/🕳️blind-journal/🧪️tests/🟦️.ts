/** 🕳️ Contract: the journal index answers `adopt`, `stale`, `publish` per put of a path from the events of every origin, and reads what was appended since the last question.
 * @see ../../../🎣️tiers/🧬️schema/🔣️.json `BlindPutCase` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {appendEventsV1,formatHlcV1} from "../../../📒️journal/🟦️.ts";
import {blindOutcomesV1,dropBlindJournalV1} from "../🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"blind-journal-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hex=(letter:string):string=>letter.repeat(64),path="🎣️tiers/notes.txt";
const put=async(store:string,origin:string,ms:number,letter:string|null,at:string=path):Promise<void>=>{await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms,counter:0},origin),operation:letter===null?"delete":"put",path:at,...letter===null?{}:{sha256:hex(letter),bytes:4,executable:false},base:null}]);};

test("the journal of every origin decides, and a later append is read at the next question",async()=>{
 const store=temp();
 await put(store,"good",1000,"a");await put(store,"other",2000,"b");
 const ask=async(letter:string,base:string|null=null)=>(await blindOutcomesV1(store,[{path,sha256:hex(letter),base,executable:false}])).get(path)!;
 expect((await ask("b")).verdict).toBe("adopt");
 expect((await ask("a")).verdict).toBe("stale");
 expect((await ask("a",hex("b"))).verdict).toBe("publish");
 expect((await ask("c")).verdict).toBe("publish");
 await put(store,"good",3000,"a");
 expect((await ask("a")).verdict).toBe("adopt");
 expect((await ask("a")).head?.sha256).toBe(hex("a"));
 await put(store,"good",4000,null);
 expect((await ask("a")).verdict).toBe("publish");
 expect((await blindOutcomesV1(store,[{path:"🎣️tiers/unknown.txt",sha256:hex("a"),base:null,executable:false}])).get("🎣️tiers/unknown.txt")!.verdict).toBe("publish");
 dropBlindJournalV1(store);
});

test("a store without origins knows no head and publishes",async()=>{
 const outcome=(await blindOutcomesV1(join(tmpdir(),"blind-journal-missing-store-0"),[{path,sha256:hex("a"),base:null,executable:false}])).get(path)!;
 expect(outcome).toEqual({verdict:"publish",older:false,head:null});
});
