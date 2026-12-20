/** 🏠️ The registry is filled in the Cargo home the offline child Cargo reads, bounded or default. */
import {test,expect} from "bun:test";
import {homedir} from "node:os";
import {join} from "node:path";
import {repositoryCargoRegistryHomeV1} from "../../🟦️.ts";
import rows from "./🔣️.json";

test("repositoryCargoRegistryHomeV1 resolves the home of the child Cargo",()=>{
 for(const row of rows)expect([row.name,repositoryCargoRegistryHomeV1(row.environment,row.inherited)]).toEqual([row.name,row.home.replace(/^~/u,homedir())]);
 expect(repositoryCargoRegistryHomeV1({},{})).toBe(join(homedir(),".cargo"));
});
