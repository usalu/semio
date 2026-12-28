/** 🧫️ Window utility choices follow shared vectors and independent SQLite selection. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import {resolveWindowUtilityV1} from "../window-utility.ts";
test("owned utility and explicit clears take precedence only for their surface",()=>{const db=new Database(":memory:"),query=db.query("select case when ?1 != ?2 or ?3 = 0 then ?4 else coalesce(?5, ?6) end as value");try{for(const row of cases){const present="utility" in row,actual=resolveWindowUtilityV1({surfaceId:row.owner,utilityId:present?row.utility:undefined},row.surface,row.scene,"select"),reference=query.get(row.surface,row.owner,Number(present),row.scene,present?row.utility:null,"select") as {value:string};expect(actual).toBe(row.expected);expect(actual).toBe(reference.value);}}finally{db.close();}});
