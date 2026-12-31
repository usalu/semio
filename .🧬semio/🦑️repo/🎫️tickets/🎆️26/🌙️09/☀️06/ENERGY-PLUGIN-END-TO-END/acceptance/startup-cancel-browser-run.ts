/** 🛑️ Run the isolated renderer cancellation gate under a Repo capacity grant. */
import {mkdir} from "node:fs/promises";
import {join,resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {scenario} from "./startup-cancel-browser.ts";
import type {Context} from "./lib.ts";
const root=resolve(import.meta.dirname,"../../../../../../../.."),out=resolve(import.meta.dirname,"../🗑️generated/startup-cancel-browser");await mkdir(out,{recursive:true});
const {chromium}=await loadPlaywrightV1(root),browser=await chromium.launch({headless:true}),page=await browser.newPage(),checks:{id:string;ok:boolean;detail:string}[]=[],errors:string[]=[];
const context:Context={page,url:"",out,downloads:[],errors,check(id,ok,detail=""){const passed=Boolean(ok);checks.push({id,ok:passed,detail});console.log(`${passed?"PASS":"FAIL"} ${id} ${detail}`);return passed},pending(id,ok,detail=""){return this.check(id,ok,detail)},measure(){},async shot(name){await page.screenshot({path:join(out,`${name}.png`)})}};
try{await scenario.run(context);await Bun.write(join(out,"result.json"),JSON.stringify({scenario:scenario.id,browser:browser.version(),checks,errors},null,2)+"\n");if(checks.some(check=>!check.ok)||errors.length||checks.length!==9)process.exitCode=1}
finally{await browser.close()}
