import {createReadStream} from "node:fs";
import {basename, dirname, join, resolve} from "node:path";
import {createInterface} from "node:readline";
import {setTimeout as delay} from "node:timers/promises";

const [owner, target, ...steps] = process.argv.slice(2);
const pid = Number(owner);
if (!Number.isSafeInteger(pid) || pid < 2 || !target || steps.length === 0) {
  throw new Error("Provide the managed S process ID, loopback URL and acceptance steps");
}
const serve = new URL(target);
if (serve.protocol !== "http:" || serve.hostname !== "127.0.0.1") {
  throw new Error("Expected an HTTP loopback URL for the managed S host");
}
while (true) {
  try { process.kill(pid, 0); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
    throw new Error("The managed playground exited before its browser host was ready", {cause: error});
  }
  const response = await fetch(serve, {signal: AbortSignal.timeout(3000)}).catch(() => undefined);
  await response?.body?.cancel();
  if (response?.ok) break;
  await delay(5000);
}
console.log("Managed S host responded at " + serve.href);
const standalone = steps.length === 1 && steps[0] === "standalone";
const mobile = steps.length === 1 && steps[0] === "mobile";
const expectedCore = process.env.XLSX_OFFICE_CORE_WASM;
if (expectedCore) {
  const workspace = resolve(import.meta.dir, "../../../../../../..");
  const {listServeInstancesV1, serveInstanceLayoutV1} = await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts"));
  const variant = standalone ? "stdio-xlsx" : "s";
  let sourceCut: {version: 1; sourceDigest: string} | undefined;
  const sourceCutLog = process.env.XLSX_SOURCE_CUT_LOG;
  if (sourceCutLog) {
    const lines = createInterface({input: createReadStream(sourceCutLog), crlfDelay: Infinity});
    let instancePath: string | undefined;
    for await (const line of lines) {
      instancePath = line.match(/\[dev\] instance (.+): \d+ of \d+ components staged/u)?.[1] ?? instancePath;
    }
    const digest = instancePath?.match(/[/\\]c[/\\]([a-f0-9]{64})[/\\]browser[/\\]/u)?.[1];
    if (!digest) throw new Error("The managed launch did not record a held playground instance");
    sourceCut = {version: 1, sourceDigest: digest};
    console.log("Browser source cut " + digest);
  }
  const lease = listServeInstancesV1(workspace, "prototype", undefined, sourceCut).find((instance: {variant: string; origin: string}) => instance.variant === variant && instance.origin === serve.origin);
  if (!lease) throw new Error("The browser URL has no matching managed instance lease");
  const layout = serveInstanceLayoutV1(workspace, lease.owner, variant, "prototype", sourceCut);
  const office = join(layout.modules, basename(dirname(expectedCore)));
  const component = await Bun.file(join(office, "🧾️receipt.json")).json();
  const activation = await Bun.file(join(layout.activation, "🔣️receipt.json")).json();
  process.env.XLSX_OFFICE_CORE_WASM = join(office, basename(expectedCore));
  console.log("Browser instance lease " + JSON.stringify(lease));
  if (component.pluginId !== "stdio-office" || !activation.plugins.some((plugin: {pluginId: string}) => plugin.pluginId === "stdio-office")) {
    throw new Error("The managed browser activation does not include the Office publication");
  }
  console.log("Office component receipt " + JSON.stringify(component));
  console.log("Browser activation receipt " + JSON.stringify(activation));
}
const child = Bun.spawn(standalone || mobile
  ? ["repo", "scheduler", "run", "--class=test", "--peak-mb=" + (process.env.E2E_MEMORY ?? "2560"), "--language=en", "--",
     "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, standalone ? "probe-xlsx-pane.ts" : "e2e-journey-mobile.ts"), ...(mobile ? [serve.href] : [])]
  : ["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "xlsx-acceptance.ts"), serve.href, ...steps], {
  env: {...process.env, ...(standalone ? {XLSX_PANE_URL: serve.href} : {})}, stdout: "inherit", stderr: "inherit", stdin: "inherit",
});
process.once("SIGINT", () => child.kill("SIGINT"));
process.once("SIGTERM", () => child.kill("SIGTERM"));
process.exitCode = await child.exited;
