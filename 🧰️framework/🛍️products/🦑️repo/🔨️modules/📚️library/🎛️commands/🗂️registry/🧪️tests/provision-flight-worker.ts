import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { dependencyProvisionPortsV1, ensureRootDependenciesV1 } from "../🥾️provision/🟦️.ts";
import { rootCommandRegistryV1 } from "../🟦️.ts";
const [root, mode] = process.argv.slice(2), signal = new AbortController();
process.on("SIGTERM", () => signal.abort(new Error("cancelled")));
const stamp = join(root!, "sealed"), calls = join(root!, "calls"), started=join(root!,"started");
writeFileSync(join(root!,"ready-"+mode),"yes");
const ports = { ...dependencyProvisionPortsV1, write: () => {}, stamp: { key: () => ({key:"stable",source:"source"}), sealed: () => existsSync(stamp) ? readFileSync(stamp,"utf8") : undefined, seal: (_:string,key:string) => writeFileSync(stamp,key) }, run: async () => { appendFileSync(calls, mode+"\n"); writeFileSync(started,"yes"); await Bun.sleep(2000); if(mode==="fail") throw Error("fixture failure"); } };
try { await ensureRootDependenciesV1(root!,rootCommandRegistryV1(),"dev",signal.signal,{SEMIO_LANGUAGE:"en"},ports); process.exitCode=0; } catch { process.exitCode=signal.signal.aborted?130:1; }
