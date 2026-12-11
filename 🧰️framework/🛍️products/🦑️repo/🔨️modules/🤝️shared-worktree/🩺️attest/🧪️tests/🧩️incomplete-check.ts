/** 🧩️ Contract: a self-check that fails only because the replica has not delivered a module or file yet is incomplete, the shared vector decides, and the Rust twin plays the same rows.
 * @see ./🧫️fixtures/daemon-identity.json
 * @see ../../🚦️canary/🟦️.ts */
import {expect,test} from "bun:test";
import {incompleteCheckV1} from "../../🚦️canary/🟦️.ts";
import identity from "./🧫️fixtures/daemon-identity.json" with {type:"json"};

test("the shared vector names every incomplete self-check",()=>{
 for(const row of identity.incomplete)expect(incompleteCheckV1(row.reason),row.id).toBe(row.incomplete);
});
