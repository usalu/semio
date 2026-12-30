/** 🚦 Reconnects the chooser after transient network loss without dropping its selected locale. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const file=join(root,"🧪️prototype/loader.ts");
export const preimage="c917de4e841c82f50456bda06831a95ab4f108a8548da40192ad49c164e3ada9";
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");

export function startupRecoveryUpdates(){
  let source=readFileSync(file,"utf8");
  assert.equal(digest(source),preimage);
  const replace=(anchor:string,replacement:string)=>{
    assert.equal(source.split(anchor).length,2,"loader recovery source anchor");
    source=source.replace(anchor,replacement);
  };
  replace('loading: "Loading IFC editor",','loading: "Loading IFC editor", waiting: "Waiting for a network connection",');
  replace('loading: "IFC-Editor wird geladen",','loading: "IFC-Editor wird geladen", waiting: "Wartet auf eine Netzwerkverbindung",');
  replace("let attempts = 0;","let attempts = 0;\nlet connections = 0;");
  replace("async function start(): Promise<void> {",`function resumeOnConnection(): void {
  connections++;
  void start();
}

async function start(): Promise<void> {`);
  replace(`  status.textContent = text.loading;
  retry.hidden = true;
  if (pending) return;
  pending = true;`,`  retry.hidden = true;
  if (!pending && attempts > 0 && !navigator.onLine) {
    status.textContent = text.waiting;
    return;
  }
  status.textContent = text.loading;
  if (pending) return;
  const connection = connections;
  let resumedDuringLoad = false;
  pending = true;`);
  replace('    retry.removeEventListener("click", start);','    retry.removeEventListener("click", start);\n    window.removeEventListener("online", resumeOnConnection);');
  replace(`    if (failed) {
      status.textContent = failed.failed;
      retry.textContent = failed.retry;
      retry.hidden = false;
    }
    attempts++;
  } finally { pending = false; }`,`    const online = navigator.onLine;
    if (failed) {
      status.textContent = online ? failed.failed : failed.waiting;
      retry.textContent = failed.retry;
      retry.hidden = !online;
    }
    attempts++;
    resumedDuringLoad = online && connections !== connection;
  } finally { pending = false; }
  if (resumedDuringLoad) void start();`);
  replace('retry.addEventListener("click", start);','retry.addEventListener("click", start);\nwindow.addEventListener("online", resumeOnConnection);');
  return new Map([[file,source]]);
}

export const updates=startupRecoveryUpdates();
const result=updates.get(file)!;
export const plan=[{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:preimage,after:digest(result),bytes:Buffer.byteLength(result)}];
export const scope="ifc-standalone-startup-recovery";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r311-plan.json",
});
