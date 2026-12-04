import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
const fixture=fileURLToPath(new URL("./🧪️case.ts",import.meta.url));
async function run(mode:string){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",fixture,mode],{stdout:"pipe",stderr:"pipe"});
 const [exit,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 expect({exit,stderr}).toEqual({exit:0,stderr:""});return stdout;
}
test("comparison retains both profile generations under the actual release invocation",async()=>{expect(await run("release")).toContain("profile-independence sample: equal");});
test("comparison accepts a prototype Original and closes both readers on disagreement",async()=>{await run("prototype");});
test("comparison verifies both held profiles against the requested checkout",async()=>{await run("snapshot");});
