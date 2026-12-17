import {createReadStream} from "node:fs";
import {basename, dirname, join, resolve} from "node:path";
import {createInterface} from "node:readline";
import {setTimeout as delay} from "node:timers/promises";
import {xlsxBrowserCommand} from "./xlsx-acceptance.ts";

const [owner, target, ...steps] = process.argv.slice(2);
const pid = Number(owner);
if (!Number.isSafeInteger(pid) || pid < 2 || !target || steps.length === 0) {
  throw new Error("Provide the managed S process ID, loopback URL and acceptance steps");
}
const sourceCutLog = process.env.XLSX_SOURCE_CUT_LOG;
const standalone = steps.length === 1 && steps[0] === "standalone";
const mobile = steps.length === 1 && steps[0] === "mobile";
const all = steps.length === 1 && steps[0] === "all";
const variant = standalone ? "stdio-xlsx" : "s";
const expectedCore = process.env.XLSX_OFFICE_CORE_WASM;
if (!standalone && (!sourceCutLog || !expectedCore)) {
  throw new Error("Integrated acceptance requires the managed launch log and Office core filename");
}
if (target === "auto" && !sourceCutLog) throw new Error("Provide the managed launch log for automatic port selection");
const servingLine = /\[dev\] serving ([a-z0-9-]+) for agent ([A-Za-z0-9._:-]+) at (http:\/\/127\.0\.0\.1:\d+)/gu;
let serve = target === "auto" ? undefined : new URL(target);
while (true) {
  try { process.kill(pid, 0); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
    throw new Error("The managed playground exited before its browser host was ready", {cause: error});
  }
  if (!serve && sourceCutLog) {
    const log = Bun.file(sourceCutLog);
    const text = await log.slice(Math.max(0, log.size - 65536)).text().catch(() => "");
    const origin = [...text.matchAll(servingLine)].filter(match => match[1] === variant).at(-1)?.[3];
    if (origin) serve = new URL(origin);
  }
  if (serve) {
    if (serve.protocol !== "http:" || serve.hostname !== "127.0.0.1") {
      throw new Error("Expected an HTTP loopback URL for the managed S host");
    }
    const response = await fetch(serve, {signal: AbortSignal.timeout(3000)}).catch(() => undefined);
    await response?.body?.cancel();
    if (response?.ok) break;
  }
  await delay(5000);
}
console.log("Managed S host responded at " + serve.href);
const origin = serve.origin;
if (expectedCore) {
  const workspace = resolve(import.meta.dir, "../../../../../../..");
  const {listServeInstancesV1, serveInstanceLayoutV1} = await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts"));
  let sourceCut: {version: 1; sourceDigest: string} | undefined;
  let launch: {owner: string; instancePath: string; componentCount: number} | undefined;
  if (sourceCutLog) {
    const lines = createInterface({input: createReadStream(sourceCutLog), crlfDelay: Infinity});
    let staging: {instancePath: string; componentCount: number} | undefined;
    for await (const line of lines) {
      const staged = line.match(/\[dev\] instance (.+): \d+ of (\d+) components staged/u);
      if (staged) staging = {instancePath: staged[1], componentCount: Number(staged[2])};
      const serving = [...line.matchAll(servingLine)].find(match => match[1] === variant && match[3] === origin);
      if (serving && staging) launch = {...staging, owner: serving[2]};
    }
    const digest = launch?.instancePath.match(/[/\\]c[/\\]([a-f0-9]{64})[/\\]browser[/\\]/u)?.[1];
    if (!digest) throw new Error("The managed launch did not record a held playground instance");
    if (!standalone && launch?.componentCount !== 3) throw new Error("The managed XLSX launch did not select three components");
    sourceCut = {version: 1, sourceDigest: digest};
    console.log("Browser source cut " + digest);
  }
  const {lease, layout} = (() => {
    const previous = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    try {
      const state = process.env.XLSX_PRODUCT_STATE_DIRECTORY;
      if (state) process.env.SEMIO_MACHINE_STATE_DIRECTORY = state;
      const lease = listServeInstancesV1(workspace, "prototype", undefined, sourceCut).find(instance =>
        instance.variant === variant && instance.origin === origin && instance.state === "serving" && (!launch || instance.owner === launch.owner));
      if (!lease) throw new Error("The browser URL has no matching managed instance lease");
      return {lease, layout: serveInstanceLayoutV1(workspace, lease.owner, variant, "prototype", sourceCut)};
    } finally {
      if (previous === undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
      else process.env.SEMIO_MACHINE_STATE_DIRECTORY = previous;
    }
  })();
  if (launch && resolve(launch.instancePath) !== resolve(layout.root)) throw new Error("The staged instance directory differs from the serving lease");
  const office = join(layout.modules, basename(dirname(expectedCore)));
  const component = await Bun.file(join(office, "🧾️receipt.json")).json();
  const activation = await Bun.file(join(layout.activation, "🔣️receipt.json")).json();
  process.env.XLSX_OFFICE_CORE_WASM = join(office, basename(expectedCore));
  console.log("Browser instance lease " + JSON.stringify(lease));
  const activePlugins = activation.plugins.map((plugin: {pluginId: string}) => plugin.pluginId).sort();
  if (component.pluginId !== "stdio-office" || !activePlugins.includes("stdio-office")) {
    throw new Error("The managed browser activation does not include the Office publication");
  }
  if (!standalone && activePlugins.join(",") !== "space,stdio,stdio-office") throw new Error("The managed XLSX activation differs from the declared plugin closure");
  console.log("Office component receipt " + JSON.stringify(component));
  console.log("Browser activation receipt " + JSON.stringify(activation));
}
const productState = process.env.XLSX_PRODUCT_STATE_DIRECTORY;
const productEnvironment = productState ? {
  SEMIO_MACHINE_STATE_DIRECTORY: productState,
  SEMIO_REPO_SELF_REINSTALL: process.env.SEMIO_REPO_SELF_REINSTALL ?? "off",
} : {};
const child = Bun.spawn(standalone || mobile
  ? xlsxBrowserCommand(standalone ? "probe-xlsx-pane.ts" : "e2e-journey-mobile.ts", mobile ? [serve.href] : [], Number(process.env.E2E_MEMORY ?? 2560))
  : [process.execPath, join(import.meta.dir, "xlsx-acceptance.ts"), serve.href, ...(all ? [] : steps)], {
  env: {...process.env, ...productEnvironment, ...(standalone ? {XLSX_PANE_URL: serve.href} : {})}, stdout: "inherit", stderr: "inherit", stdin: "inherit",
});
process.once("SIGINT", () => child.kill("SIGINT"));
process.once("SIGTERM", () => child.kill("SIGTERM"));
process.exitCode = await child.exited;
