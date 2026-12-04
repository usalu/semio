import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️preflight.json" with {type:"json"};
import {assertProjectedOverlayPathV1} from "../📏️preflight/🟦️.ts";

test("overlay preflight keeps the exact inclusive path bound",()=>{
 using db=new Database(":memory:");const oracle=db.query("select ? + 1 + length(?) <= 256 as allowed");
 for(const row of fixture.cases){const root="/"+"a".repeat(row.rootLength-1);let allowed=true;try{assertProjectedOverlayPathV1(root,row.relative);}catch{allowed=false;}expect(allowed).toBe(row.allowed);expect(Boolean((oracle.get(row.rootLength,row.relative) as {allowed:number}).allowed)).toBe(row.allowed);}
});
