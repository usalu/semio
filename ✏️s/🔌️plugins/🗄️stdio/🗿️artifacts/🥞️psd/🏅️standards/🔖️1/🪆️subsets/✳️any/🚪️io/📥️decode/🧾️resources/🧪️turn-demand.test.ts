import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import sum from "lodash/sum";

test("resource turn logical requests agree with independent byte accounting",()=>{
 for(const row of readFileSync(new URL("./🧪️turn-demand.csv",import.meta.url),"utf8").trim().split(/\r?\n/).slice(1)){
  const [budgetText,table,name,data,copy,work,publish]=row.split(",");const budget=Number(budgetText),active=budget>0,bytes=active?Math.min(budget-1,sum([3,3])):0;
  expect([Number(table),Number(name),Number(data),Number(copy),Number(work),publish==="true"]).toEqual([Number(active),active?3:0,active?3:0,bytes,bytes+Number(active),active&&bytes===6]);
 }
});
