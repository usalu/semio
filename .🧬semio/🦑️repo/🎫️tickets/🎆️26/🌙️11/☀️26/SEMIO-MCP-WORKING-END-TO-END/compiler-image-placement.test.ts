import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./compiler-image-placement.json";
import {useFundedCompilerPlacementV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🎚️placement.ts";
test("funded compiler placement follows the actual host and candidate",()=>{const db=new Database(":memory:");try{for(const row of cases){const expected=db.query("select ?1='darwin' and ?2 and ?3 as value").get(row.platform,+row.sameOwner,+row.present) as {value:number};expect(useFundedCompilerPlacementV1(row.platform,row.sameOwner,row.present)).toBe(row.funded);expect(Boolean(expected.value)).toBe(row.funded);}}finally{db.close();}});
