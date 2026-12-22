/** 🖥️ Runs acceptance against the origin announced by the managed playground. */
import assert from "node:assert/strict";
import {createWriteStream} from "node:fs";
import {open} from "node:fs/promises";
import {spawn} from "node:child_process";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as delay} from "node:timers/promises";

const [renderer,log,owner,launcher] = process.argv.slice(2);
assert.ok(renderer === "react" || renderer === "wgpu","Expected React or WGPU");
assert.match(owner,/^[1-9][0-9]*$/u);
const ticket=dirname(fileURLToPath(import.meta.url));
const root=resolve(process.cwd());
const ready=renderer === "react" ? /\[dev\] serving shooting for agent .*? at (https?:\/\/[^\s]+)/u : /WGPU browser ready: (https?:\/\/[^\s]+)/u;
let target;
while (!target) {
  const file=await open(log);
  let match;
  try {
    const {size}=await file.stat();
    const length=Math.min(size,65536), buffer=Buffer.alloc(length);
    const {bytesRead}=await file.read(buffer,0,length,size-length);
    match=ready.exec(buffer.toString("utf8",0,bytesRead));
  } finally { await file.close(); }
  if (match) {
    target=new URL(match[1]);
    break;
  }
  process.kill(Number(owner),0);
  await delay(2500);
}
target.searchParams.set("plugin","shooting");
const env={...process.env,SEMIO_PROBE_URL:target.href,SEMIO_WGPU_PROBE_URL:target.href,SEMIO_PROBE_SOURCE_ROOT:root};
const probes=renderer === "react" ? [
  ["export","browser-export-probe.mjs"],
  ["cancel","browser-cancel-probe.mjs"],
  ["locale","browser-shooting-locale.mjs","react",target.href],
] : [
  ["workflow","browser-wgpu-probe.mjs"],
  ["locale","browser-shooting-locale.mjs","wgpu",target.href],
];
const occlusionProbes=["mesh","brep","depth","large","perspective","reflected"].map(fixture=>["occlusion-"+fixture,"browser-occlusion-probe.mjs"]);
probes.unshift(...occlusionProbes);
console.log(renderer+" at "+target.href);
for (const [label,script,...args] of probes) {
  const output=createWriteStream(join(ticket,"🗑️generated",renderer+"-actual-"+label+".log"));
  const childEnv=label.startsWith("occlusion-") ? {
    ...env, SEMIO_OCCLUSION_RENDERER:renderer,
    SEMIO_OCCLUSION_GLB:join(ticket,"🗑️generated","occlusion",label.slice("occlusion-".length)+".glb"),
  } : env;
  const child=spawn(launcher,["--language=en","tools","exec","--light","bun","--",join(ticket,script),...args],
    {cwd:root,env:childEnv,stdio:["ignore","pipe","pipe"]});
  child.stdout.pipe(output,{end:false});
  child.stderr.pipe(output,{end:false});
  const [status,signal]=await new Promise((pass,fail) => {
    child.once("error",fail);
    child.once("close",(...args) => pass(args));
  });
  await new Promise(resolve => output.end(resolve));
  console.log(label+" exited "+(signal ?? status));
  if (status !== 0) process.exitCode=1;
}
