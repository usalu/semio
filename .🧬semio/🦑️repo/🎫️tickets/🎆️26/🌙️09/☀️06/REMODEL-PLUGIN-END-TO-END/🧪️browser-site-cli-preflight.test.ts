import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import {expect, test} from "bun:test";

const browserSite = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site";
const selection = `${browserSite}/🧭️selection/🧪️tests/🔣️.json`;

test("the browser-site entry dispatches the canonical receipt-producing runner", async () => {
 const [entry, runner] = await Promise.all([
  import(pathToFileURL(resolve(browserSite, "🟦️.ts")).href),
  import(pathToFileURL(resolve(browserSite, "🏗️run/🟦️.ts")).href),
 ]);
 expect(entry.runNativeBrowserSiteV1).toBe(runner.runNativeBrowserSiteV1);
});

test("the installed entry refuses a prototype browser-site before asking for dependencies",async()=>{
 const cases=await Bun.file(selection).json() as readonly {args:readonly string[];expected:unknown}[];
 const prototype=cases.find(row=>row.args.at(-1)==="prototype");
 expect(prototype?.expected).toBeNull();
 if(!prototype)throw Error("The prototype refusal fixture is required");
 const process=Bun.spawn([...prototype.args],{stdout:"pipe",stderr:"pipe",signal:AbortSignal.timeout(6000)});
 const [status,stderr]=await Promise.all([process.exited,new Response(process.stderr).text()]);
 expect(status).toBe(1);
 expect(stderr).toContain("Invalid browser request profile");
 expect(stderr).not.toContain("[dependencies]");
},8000);
