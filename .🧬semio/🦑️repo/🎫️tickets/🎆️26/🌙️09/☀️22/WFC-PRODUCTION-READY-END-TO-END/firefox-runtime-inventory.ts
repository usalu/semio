import { readdir, stat } from "node:fs/promises";
import { loadPlaywrightV1, playwrightBrowsersPathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
const root=process.cwd(), cache=playwrightBrowsersPathV1(root), pw=await loadPlaywrightV1(root);
console.log(JSON.stringify({cache,entries:await readdir(cache).catch(()=>[]),engines:await Promise.all(["chromium","webkit","firefox"].map(async name=>{const executable=pw[name].executablePath();return {name,executable,exists:await stat(executable).then(s=>s.isFile()).catch(()=>false)}}))}));
