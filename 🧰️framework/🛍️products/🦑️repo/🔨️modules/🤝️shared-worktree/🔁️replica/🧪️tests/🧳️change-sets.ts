/** 🧳️ Contract of the change set module: a set lands whole or not at all, a failure restores every previous file, a stop before the commit leaves the tree untouched, a crash leaves an open ledger row, the verdict of a table follows `SetVerdictCase`. */
import {afterAll,expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {ChangeSetsV1,commitSetV1,openSetsV1,setLedgerV1} from "../🧳️change-sets/🟦️.ts";

const scratch:string[]=[];
const root=():string=>{const path=mkdtempSync(join(tmpdir(),"sets-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch){try{chmodSync(join(path,"locked"),0o755);}catch{}rmSync(path,{recursive:true,force:true});}});
const text=(value:string):Uint8Array=>new TextEncoder().encode(value);
const put=(base:string,path:string,value:string):void=>{mkdirSync(join(base,...path.split("/").slice(0,-1)),{recursive:true});writeFileSync(join(base,...path.split("/")),value);};
const read=(base:string,path:string):string=>readFileSync(join(base,...path.split("/")),"utf8");

test("a complete set lands whole: puts, a new directory and a delete",()=>{
 const base=root();put(base,"src/a.ts","old a");put(base,"src/gone.ts","gone");
 const seen:number[]=[];
 expect(commitSetV1(base,"s1",[{path:"src/a.ts",bytes:text("new a")},{path:"src/b.ts",bytes:text("new b")},{path:"lib/c.ts",bytes:text("new c")},{path:"src/gone.ts",bytes:null}],()=>false,done=>seen.push(done))).toBe(true);
 expect([read(base,"src/a.ts"),read(base,"src/b.ts"),read(base,"lib/c.ts"),existsSync(join(base,"src","gone.ts"))]).toEqual(["new a","new b","new c",false]);
 expect(seen).toEqual([1,2,3,4]);
 expect(readdirSync(join(base,"src")).sort()).toEqual(["a.ts","b.ts"]);
 expect(setLedgerV1(base).map(row=>row.event)).toEqual(["set-applying","set-applied"]);
 expect(openSetsV1(base)).toEqual([]);
});

test("a stop while staging applies nothing and leaves no staged copy",()=>{
 const base=root();put(base,"a.ts","old a");let calls=0;
 expect(commitSetV1(base,"s2",[{path:"a.ts",bytes:text("new a")},{path:"b.ts",bytes:text("new b")}],()=>++calls>1)).toBe(false);
 expect(read(base,"a.ts")).toBe("old a");expect(readdirSync(base)).toEqual(["a.ts"]);
 expect(setLedgerV1(base)).toEqual([]);
});

test("a failure in the commit restores every previous file",()=>{
 const base=root();put(base,"a.ts","old a");mkdirSync(join(base,"locked"));
 chmodSync(join(base,"locked"),0o555);
 const landed=(()=>{try{return commitSetV1(base,"s3",[{path:"a.ts",bytes:text("new a")},{path:"locked/b.ts",bytes:text("new b")}]);}catch{return false;}})();
 chmodSync(join(base,"locked"),0o755);
 if(process.getuid?.()===0)return;
 expect(landed).toBe(false);
 expect(read(base,"a.ts")).toBe("old a");expect(existsSync(join(base,"locked","b.ts"))).toBe(false);
});

test("a crash between the log and the end leaves the set open",()=>{
 const base=root();mkdirSync(join(base,".cache","f","sets"),{recursive:true});
 writeFileSync(join(base,".cache","f","sets","ledger.jsonl"),`${JSON.stringify({event:"set-applying",id:"s4",files:[]})}\n${JSON.stringify({event:"set-applying",id:"s5",files:[]})}\n${JSON.stringify({event:"set-applied",id:"s5"})}\n`);
 expect(openSetsV1(base)).toEqual(["s4"]);
});

test("the table judges a set by its members, its age and its conflicts",()=>{
 const sets=new ChangeSetsV1(),at=(seconds:number)=>1_000_000+seconds*1000;
 for(const [index,path] of ["a","b"].entries())sets.note("h1",3,{path,hlc:`h${index}`,sha256:"x"},at(0));
 const all=(state:"ready"|"conflict"|"missing")=>()=>state;
 expect(sets.verdict("h1",all("ready"),false,at(10),at(0))).toBe("wait");
 expect(sets.verdict("h1",all("ready"),false,at(70),at(0))).toBe("escalate");
 expect(sets.verdict("h1",all("ready"),false,at(300),at(0))).toBe("abandon");
 sets.note("h1",3,{path:"c",hlc:"h2",sha256:"x"},at(1));
 expect(sets.verdict("h1",all("ready"),false,at(2),at(0))).toBe("apply");
 expect(sets.verdict("h1",all("ready"),true,at(2),at(0))).toBe("veto");
 expect(sets.verdict("h1",member=>member.path==="b"?"conflict":"ready",false,at(900),at(0))).toBe("conflict");
 expect(sets.verdict("h1",all("ready"),false,at(2000),at(0))).toBe("release");
 expect(sets.verdict("unknown",all("ready"),false,at(0),at(0))).toBeUndefined();
});
