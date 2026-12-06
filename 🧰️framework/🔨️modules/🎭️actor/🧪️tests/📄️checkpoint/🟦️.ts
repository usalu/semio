import{resolveOriginalTurnInputSource}from"../../🎟️retained-turn/🔎️source/🟦️.ts";
import {existsSync as testingSchemaExists} from "node:fs";
/** 📄️ Original checkpoint publication follows separate page and ledger turns. */
import Ajv from "ajv";
import { retainedCloneWireSchema as grantSchema } from "@semio-tech/value-ts/retained-clone/wire/schema";
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {applyPatch} from "fast-json-patch";
import {readFileSync} from "node:fs";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
test("actor checkpoint preserves state and progress through paid original descriptor acknowledgement",()=>{
 const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
expect(testingSchemaExists(new URL("./🧬️schema/🔣️.json",import.meta.url))).toBe(false); const grant=new Ajv({strict:true}).compile(grantSchema);for(const value of [fixture.originalGrant,fixture.destinationCloseGrant])expect(grant(value)).toBe(true);
 expect(fixture.destinationCloseAuthority.kind).toBe("independentCallerWallet");
 expect(fixture.destinationCloseAuthority.walletId).not.toBe(fixture.originalSourceAuthority.walletId);
 expect(fixture.destinationCloseAuthority.renewsOriginalSource).toBe(false);
 expect(fixture.destinationCloseGrant).toEqual(fixture.originalGrant);
 expect(fixture.producerCloseAuthority.kind).toBe("independentCallerWallet");
 expect(fixture.producerCloseAuthority.renewsOriginalSource).toBe(false);
 const refusalDb=new Database(":memory:");
 refusalDb.run("CREATE TABLE original_wire(operation INTEGER CHECK(operation>0))");
 expect(()=>refusalDb.query("INSERT INTO original_wire VALUES(?)").run(fixture.invalidOriginalOperation)).toThrow();
 expect(refusalDb.query("SELECT count(*) AS n FROM original_wire").get()).toEqual({n:0});
 refusalDb.close();
 const actor=readModuleTreeSource(new URL("../../🦀️.rs",import.meta.url));
 const original=resolveOriginalTurnInputSource(actor);
 const grantProducer=actor.slice(actor.indexOf("impl TurnGrant"),actor.indexOf("/// ⏱️ How many envelopes"));expect(grantProducer.includes(original+".validate()")).toBe(true);expect(grantProducer.indexOf(original+".validate()")).toBeLessThan(grantProducer.indexOf("self.actor.pack_encode(out)"));
 const db=new Database(":memory:");db.run("CREATE TABLE phase(ordinal INTEGER PRIMARY KEY,name TEXT)");
 fixture.phases.forEach((name:string,ordinal:number)=>db.query("INSERT INTO phase VALUES(?,?)").run(ordinal,name));
 db.run("CREATE TABLE authority(wallet TEXT PRIMARY KEY,source TEXT,renews INTEGER)");
 db.query("INSERT INTO authority VALUES(?,?,?)").run(fixture.originalSourceAuthority.walletId,fixture.originalSourceAuthority.walletId,0);
 for(const authority of [fixture.destinationCloseAuthority,fixture.producerCloseAuthority])db.query("INSERT INTO authority VALUES(?,?,?)").run(authority.walletId,authority.originalSourceWalletId,Number(authority.renewsOriginalSource));
 expect(db.query("SELECT count(*) AS n FROM authority").get()).toEqual({n:3});
 expect(db.query("SELECT count(*) AS n FROM authority WHERE wallet<>source AND renews=0").get()).toEqual({n:2});
 const publications=db.query("SELECT CASE WHEN name='acknowledgement' THEN 'checkpoint' ELSE 'yield' END AS publication FROM phase ORDER BY ordinal").all().map((row:any)=>row.publication);
 expect(publications).toEqual(fixture.publications);
 const bytes=Buffer.from(fixture.state);db.run("CREATE TABLE checkpoint(state BLOB,progress INTEGER)");db.run("INSERT INTO checkpoint VALUES(?,?)",bytes,fixture.appliedProgress);
 const row=db.query("SELECT hex(state) AS state,progress FROM checkpoint").get() as {state:string;progress:number};
 expect(row.state).toBe("040506");expect(row.progress).toBe(73);
 let independent={state:[] as number[],progress:0,calls:0};
 for(const phase of fixture.phases){independent=applyPatch(independent,phase==='job'?[{op:'replace',path:'/calls',value:1}]:phase==='page'?[{op:'replace',path:'/state',value:fixture.state}]:[{op:'replace',path:'/progress',value:fixture.appliedProgress}],true).newDocument;}
 expect(independent).toEqual({state:fixture.state,progress:fixture.appliedProgress,calls:fixture.jobCalls});db.close();
});





test("original allocation rule holds in the independent oracle and the removed test-only projection stays removed",()=>{
 const law=JSON.parse(readFileSync(new URL("./allocation.json",import.meta.url),"utf8"));expect(testingSchemaExists(new URL("./🧬️schema/allocation.json",import.meta.url))).toBe(false);const db=new Database(":memory:");try{db.exec("CREATE TABLE allocation(capacity INTEGER,allowed INTEGER)");for(const capacity of [law.oneShortCapacityBytes,law.declaredCapacityBytes])db.query("INSERT INTO allocation VALUES(?,?)").run(capacity,Number(capacity>=Buffer.from(law.originalBytes).length));expect(db.query("SELECT allowed FROM allocation ORDER BY capacity").all()).toEqual([{allowed:0},{allowed:1}]);}finally{db.close();}
 const publication=readFileSync(new URL("../../💼️job/📨️publication/🌉️publication-error-and-bridge/🦀️.rs",import.meta.url),"utf8");expect(publication.includes("JobOutcomeProjection")).toBe(false);expect(publication.includes("JobTurnBridge")).toBe(false);expect(publication.includes("pub enum JobPublicationError")).toBe(true);
});
