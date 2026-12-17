/** 🧰 Load checked coordinator memory modules and the staged pool in a private test graph. */
import { plugin } from "bun";
import { createHash } from "node:crypto";
import { relative } from "node:path";
import { readFileSync } from "node:fs";

const { candidate, modules } = await Bun.file(new URL("./🗑️generated/worker-memory-immediate-peer-modules-dec13.json", import.meta.url)).json();
const digest = body => createHash("sha256").update(body).digest("hex");
if (modules[candidate.path].sha !== candidate.base || digest(candidate.body) !== candidate.sha) {
  throw new Error("invalid memory candidate");
}
const entries = new Map(Object.entries(modules));
for (const [path, module] of entries) {
  if (digest(module.body) !== module.sha) throw new Error(`unverified coordinator module ${path}`);
}
plugin({
  name: "coordinator-memory-candidate",
  setup(build) {
    build.onLoad({filter: /(?:slice-pool[\\/](?:🧱️limit[\\/])?🟨️\.mjs|📈️grant-growth[\\/]🟦️\.ts)$/u}, args => {
      const path = relative(process.cwd(),args.path).replaceAll("\\","/");
      const module = entries.get(path);
      if (!module) return;
      const local = digest(readFileSync(args.path,"utf8"));
      if (local !== module.local && local !== module.sha) throw new Error(`changed local module ${path}`);
      const body = path === candidate.path && process.env.SEMIO_TICKET_MEMORY_PEER_BASELINE!=="1" ? candidate.body : module.body;
      return {contents:body,loader:path.endsWith(".ts")?"ts":"js"};
    });
  },
});
