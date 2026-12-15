/** 🧭️ Contract: the vectors of the declared workspace check are exactly what the independent Python oracle derives from the schema policy, and every vector names its expansion or `null`.
 * @see ../🧭️check-route/🦀️.rs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{requireTestToolV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import rows from"./check-route.json";
import route from"../🧬️schema/check-route.json";

test("the vectors of the workspace check equal the answers of the independent oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./check-route-oracle.py",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout);
 expect(answers.length).toBe(rows.length);
 for(const[index,row]of rows.entries())expect(answers[index],row.name).toEqual(row.expand);
 expect(rows.some(row=>row.expand===null)&&rows.some(row=>row.expand!==null)).toBe(true);
 for(const row of rows)if(row.expand!==null){expect(row.expand[0]).toBe("--store="+route.const.store);expect(row.expand).toContain(route.const.delimiter);}
});
