import assert from "node:assert/strict";
import { createPublicationRegistry } from "./browser-witness.ts";
const h={},r=createPublicationRegistry(),t={receiver:7,operation:9n,generation:3n,sequence:4,attempt:1};
const l=r.open(h,7), end=r.effect(h,t);l.join.bind(t);let done=false;const p=l.join.wait(undefined,1).then(x=>{done=true;return x});r.retire(h,7);await new Promise(x=>setTimeout(x,5));assert.equal(done,false);end(true);assert.equal(await p,false);l.close();
const other=r.open(h,7);other.join.bind(t);const end2=r.effect(h,t);const drain=other.join.drain();end2(false);await drain;other.close();console.log("retirement and drain passed");
