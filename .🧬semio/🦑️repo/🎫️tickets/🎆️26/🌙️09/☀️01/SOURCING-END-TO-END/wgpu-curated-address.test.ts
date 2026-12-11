import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { curatedStepper } from "./wgpu-curated-address.ts";

test("row, column, window and retirement are exact and unambiguous",()=>{
 const node={role:"spinbutton",key:"host.row.beam-kvh-c24.curated.stepper",valueNow:5};const pool={windowId:"sourcingPool",nodes:[node]};const other={windowId:"sourcingCurated",nodes:[{...node,key:"host.row.beam-kvh-c24.count.stepper"}]};
 expect(curatedStepper([pool,other],/sourcing.?pool/iu,"beam-kvh-c24","curated").node).toBe(node);
 expect(()=>curatedStepper([other],/sourcing.?pool/iu,"beam-kvh-c24","curated")).toThrow();
 expect(()=>curatedStepper([pool,pool],/sourcing.?pool/iu,"beam-kvh-c24","curated")).toThrow();
 expect(()=>curatedStepper([pool],/sourcing.?pool/iu,"beam-kvh-c2","curated")).toThrow();
});

test("managed smoke executes counts in each locale before final verdict",()=>{
 const smoke=readFileSync(new URL("./wgpu-grid-keyboard-smoke.ts",import.meta.url),"utf8");
 expect(smoke.indexOf('for (const language of locales')).toBeLessThan(smoke.indexOf('receipt.curatedCounts = await curatedCountAcceptance(page)'));
 expect(smoke.indexOf('receipt.curatedCounts = await curatedCountAcceptance(page)')).toBeLessThan(smoke.indexOf('pass: true'));
 expect(smoke).not.toContain('getByRole("row").filter');
});
