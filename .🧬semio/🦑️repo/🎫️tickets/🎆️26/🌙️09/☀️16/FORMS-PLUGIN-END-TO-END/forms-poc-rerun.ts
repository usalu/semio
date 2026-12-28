/** ♻️ Revalidates and reruns the two Forms POC journeys against an isolated retained package. */
import { mkdtemp, readFile, realpath } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve } from "node:path";
import { publishStaticSite, type StaticSitePublicationInput } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with {type:"json"};
import { runFormsPocSmoke } from "./forms-poc.ts";

type Changes = {readonly write:readonly string[];readonly replace:readonly string[];readonly remove:readonly string[];readonly unchanged:readonly string[]};
/** 🧭️ Admits only a retained directory name created by the POC. */
export function checkRetainedPocName(name: string): string {
 if (!/^p-[A-Za-z0-9]{6}$/u.test(name)) throw Error("A retained POC directory name is required");
 return name;
}
/** ⚖️ Refuses any difference between packed source and its recorded preview. */
export function requireUnchangedPoc(changes: Changes): void {
 if (changes.write.length || changes.replace.length || changes.remove.length || !changes.unchanged.length) throw Error("Retained POC package differs from preview");
}
/** 🔍️ Uses the canonical publisher to verify retained bytes without writing to the preview. */
export async function verifyRetainedPoc(input: Omit<StaticSitePublicationInput,"dryRun"|"changes">): Promise<void> {
 let changes: Changes | undefined;
 await publishStaticSite({...input,dryRun:true,changes:value => {changes=value;}});
 if (!changes) throw Error("Retained POC publication comparison missing");
 requireUnchangedPoc(changes);
}

if (import.meta.main) {
 const [name,...extra] = process.argv.slice(2);
 if (!name || extra.length) throw Error("Usage: forms-poc-rerun.ts <retained p- directory name>");
 checkRetainedPocName(name);
 const root=resolve(import.meta.dir,"../../../../../../.."), generated=await realpath(join(import.meta.dir,"🗑️generated")), work=join(generated,name);
 if (await realpath(work)!==work || await realpath(join(work,"b"))!==join(work,"b") || await realpath(join(work,"v"))!==join(work,"v")) throw Error("Retained POC paths must remain in their original directory");
 const cancel=new AbortController(), stop=()=>cancel.abort();
 process.once("SIGINT",stop); process.once("SIGTERM",stop);
 try {
  await verifyRetainedPoc({source:join(work,"b"),target:join(work,"v"),site:sites.forms,image:await readFile(join(root,sites.forms.image)),forbiddenWords:[userInfo().username],signal:cancel.signal});
  const output=await mkdtemp(join(generated,"j-"));
  console.log(`Retained retry results: ${output}`);
  const {server,origin}=await serveStaticSite(join(work,"v"));
  try {
   console.log(`Preview: ${origin}`);
   await runFormsPocSmoke(origin,output,cancel.signal);
   console.log(`Forms POC passed both languages: ${origin} (Ctrl-C to stop)`);
   if (!cancel.signal.aborted) await new Promise<void>(done=>cancel.signal.addEventListener("abort",()=>done(),{once:true}));
  } finally {await closeStaticSite(server);}
 } finally {process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}
}
