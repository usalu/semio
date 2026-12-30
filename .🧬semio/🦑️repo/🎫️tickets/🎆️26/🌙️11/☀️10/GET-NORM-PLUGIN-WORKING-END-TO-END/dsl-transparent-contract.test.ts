import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import fixture from "./dsl-transparent-contract.json";

test("transparent owned receiver implements its real trait and retains paid closure",()=>{
 const root="🧰️framework/🔨️modules/🗣️dsl/🧬️schema/",trait=readFileSync(root+"🫴️receiving/📥️owned/🧬️contract/🦀️.rs","utf8").split("pub trait OwnedFieldReceiving<T:RetireOwned>:Send+'static{")[1]!.split("\n}")[0]!,impl=readFileSync(root+"🪞️transparent/🦀️.rs","utf8").split("impl<W:TransparentField>OwnedFieldReceiving<W>for TransparentReceiving<W>{")[1]!.split("\n}\n")[0]!;
 const methods=(text:string)=>[...text.matchAll(/\bfn\s+(\w+)\s*\(/gu)].map(row=>row[1]!);const actual=methods(impl),declared=methods(trait),db=new Database(":memory:");
 try{const invalid=db.query("select value from json_each(?1) where value not in (select value from json_each(?2))").all(JSON.stringify(actual),JSON.stringify(declared));expect(invalid).toEqual([]);for(const name of fixture.removed)expect(actual).not.toContain(name);for(const name of fixture.retained)expect(actual).toContain(name);expect(impl).toContain("self.child.close_step");expect(impl).toContain("self.inner.close_step");expect(impl).toContain("self.output.close_step");}finally{db.close();}
});
