import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, realpath, rm } from "node:fs/promises";
import { userInfo } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { publishStaticSite, type StaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { resolveStaticSiteDirectories } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🏃️execution/🟦️.ts";
import { createVisualReceipt, completeVisualStage, assertVerifiedPreview } from "./dwg-visual-retention.mjs";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const [source, target] = process.argv.slice(2);
assert.ok(source && target && process.argv.length === 4, "Expected a built distribution and the DWG Pages checkout");
const { distribution, checkout } = await resolveStaticSiteDirectories(source,target);
const site: StaticSite = sites.dwg;
assert.equal((await readFile(join(checkout,"CNAME"),"utf8")).trim(),site.host);
const ticket = dirname(fileURLToPath(import.meta.url));
const root = await realpath(process.cwd());
const abort = new AbortController();
const stop = () => abort.abort(new Error("DWG release staging cancelled"));
const report = (label:string, done:number, total:number) => {
  if (done===total || done%100===0) console.log(`${label} ${done}/${total}`);
};
process.once("SIGINT",stop);
process.once("SIGTERM",stop);
try {
  const generated = join(ticket,"🗑️generated");
  const image = await readFile(resolve(root,site.image));
  const options = {source:distribution,target:checkout,site,image,signal:abort.signal,forbiddenWords:[userInfo().username]};
  await publishStaticSite({...options,dryRun:true,
    progress:({phase,done,total})=>report("DWG preview "+phase,done,total),
    inspectPreview: async (preview, verifiedPreview) => {
      const {server,origin} = await serveStaticSite(preview);
      let visual;
      try {
        visual = await createVisualReceipt(generated,origin);
      } catch(error) { await closeStaticSite(server);throw error; }
      const checkPreview = () => assertVerifiedPreview(preview,verifiedPreview.files,abort.signal,(done,total)=>report("DWG proof verify",done,total));
      try {
        await completeVisualStage({...visual,preview,generated,files:verifiedPreview.files,signal:abort.signal},{
          verify: () => new Promise<void>((complete,reject)=>{
            console.log("Packed DWG candidate: "+preview);
            const args = ["tools","exec","--light","node","--",join(ticket,"verify-dwg-origin.mjs"),origin,"30",visual.receiptPath,visual.nonce];
            const test = spawn("repo",args,{stdio:"inherit",signal:abort.signal});
            let failure: Error | undefined;
            test.once("error",error=>{failure=error;});
            test.once("close",(code,signal)=>failure!==undefined?reject(failure):code===0?complete():reject(new Error("Packed DWG verification ended with "+(signal??code))));
          }),
          close: () => closeStaticSite(server),
          publish: async () => {
            await checkPreview();
            const receipt = await publishStaticSite({...options,verifiedPreview:{scope:"publication",receipt:verifiedPreview},
              progress:({phase,done,total})=>report("DWG Pages "+phase,done,total),
            });
            console.log("Staged "+receipt.files.length+" verified DWG Pages files in "+relative(root,checkout));
          },
          checkPreview,
          onRetained: proof => console.log("Browser-proven DWG preview: "+join(proof,"v")),
          reportError: error => console.error("Could not retain the browser-proven DWG preview:",error),
        });
      } finally { await rm(visual.directory,{recursive:true,force:true}).catch(error=>console.error("Visual receipt cleanup failed:",error)); }
    },
  });
} finally {
  process.removeListener("SIGINT",stop);
  process.removeListener("SIGTERM",stop);
}
