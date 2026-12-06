import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createNxGraphReadLifetimeV1} from "../../🟦️.ts";
import {NxGraphReaderRefusedErrorV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Refusal"});
const refusal=(run:()=>unknown):NxGraphReaderRefusedErrorV1=>{try{run();}catch(error){return error as NxGraphReaderRefusedErrorV1;}throw Error("Refusal expected");};

test("neutral reader pool refusal after a failed read carries that first failure with message code and namespace",async()=>{
 const pool=createNxGraphReadLifetimeV1("namespace-a"),failure=Object.assign(Error("journal observer unavailable"),{code:"ENXOBSERVER"});
 await pool.accept(async()=>{throw failure;}).catch(()=>undefined);
 const refused=refusal(()=>pool.accept(async()=>1));
 expect(refused).toBeInstanceOf(NxGraphReaderRefusedErrorV1);expect(refused.cause).toBe(failure);expect(refused.reason).toBe("failed");expect(refused.namespace).toBe("namespace-a");expect(refused.first).toEqual({message:"journal observer unavailable",code:"ENXOBSERVER"});
 expect(refused.en).toContain("Bounded live graph reader admission required");expect(refused.en).toContain("journal observer unavailable");expect(refused.de).toContain("erster Fehler: journal observer unavailable");
 expect(validate(refused.toJSON())).toBe(true);expect((await pool.close())[0]).toBe(failure);
});

test("neutral reader pool refusals name the closed and the pending limit reasons",async()=>{
 const pool=createNxGraphReadLifetimeV1("namespace-b");let resume!:()=>void;const gate=new Promise<void>(accept=>{resume=accept;}),work=Array.from({length:32},()=>pool.accept(()=>gate));
 const full=refusal(()=>pool.accept(async()=>0));expect(full.reason).toBe("pending-limit");expect(full.first).toBeNull();expect(validate(full.toJSON())).toBe(true);
 const close=pool.close(),closed=refusal(()=>pool.accept(async()=>0));expect(closed.reason).toBe("closed");expect(closed.namespace).toBe("namespace-b");expect(validate(closed.toJSON())).toBe(true);
 resume();await Promise.all(work);await close;
});
