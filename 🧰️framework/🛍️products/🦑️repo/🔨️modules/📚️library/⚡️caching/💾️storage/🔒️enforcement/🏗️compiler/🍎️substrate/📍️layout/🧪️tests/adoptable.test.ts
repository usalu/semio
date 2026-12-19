import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import cases from "./adoptable.json";
import {repositoryAdoptableDarwinCompilerPlacementV1} from "../⚓️active.ts";

const placement={marker:"lane"} as never;

test.each(cases.cases)("a lane is adoptable exactly when it is quoted and committed, as the compiler store adopts it: $name",row=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT ?1 AND ?2").values(Number(row.quoted),Number(row.committed))[0]![0];
 expect(Boolean(oracle)).toBe(row.adoptable);
 const quote=()=>{if(!row.quoted)throw Error("Original Darwin compiler parent cannot fund the quoted lane");return placement;};
 expect(repositoryAdoptableDarwinCompilerPlacementV1("/repo",quote,()=>row.committed)).toBe(row.adoptable?placement:undefined);
});
