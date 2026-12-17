import { randomBytes } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { connectedRuntimePaths } from "./connected-runtime-path.ts";
import { machinePathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { hubProbeSignIn } from "@semio-tech/framework-os/modules/directory/testkit/client-probe";
import { hubSeedTrustedCatalog } from "../../../../../../../🌎️hub/🤝️integration-harness/🟦️.ts";
import { LOCAL_READINESS_STALL_BOUND_MS, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { advanceLocalHubReadinessProgressV1, type LocalHubReadinessProgressV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🎛️host/🟦️.ts";
import { receiveScriptProcessInvocation, scriptInvocationEnvironment } from "@semio-tech/process/routing";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { pdfTicketOutputV1 } from "./connected-output.ts";

/** 🏠️ Runs the genuine Hub and PDF connected probe with private test data and credentials. */
await receiveScriptProcessInvocation(process.env, async invocation => {
const dir = await pdfTicketOutputV1(invocation, import.meta.dir);
const { repositoryRoot, codeRoot } = readNativeCallerAuthorityV1(invocation.capabilities);
const authOnly = process.argv[2] === "--auth-only";
if (process.argv.length > 3 || (process.argv[2] && !authOnly)) throw new Error("Expected no argument or --auth-only");
if (!authOnly && !process.env.SEMIO_OS_MCP_BIN) throw new Error("The connected PDF journey requires the owned published MCP executable");
const activationRoot = process.env.PDF_CONNECTED_ASSETS_ROOT;
if (!authOnly && !activationRoot) throw new Error("The connected PDF journey requires the verified activation root from its release owner");
const root = await mkdtemp(join(dir, "hub-local-"));
const binary = process.env.PDF_CONNECTED_HUB_BIN;
if (!binary) throw new Error("PDF_CONNECTED_HUB_BIN must point to the built os-hub executable");
const accounts = ["Ada", "Lin"].map(name => ({
  name, email: name.toLowerCase() + "@pdf-peer.invalid", password: randomBytes(24).toString("base64url"),
}));
const catalogSource = process.env.PDF_CONNECTED_CATALOG_ROOT;
const generation = catalogSource ? hubSeedTrustedCatalog(catalogSource, root) : undefined;
if (!authOnly && !generation) throw new Error("The connected PDF journey requires a published trusted catalog");
const env = {
  ...process.env,
  OS_HUB_MODE: "production", OS_HUB_BIND: "127.0.0.1", OS_HUB_PORT: "0",
  OS_HUB_DATA: root, OS_HUB_ADMIN_SUBJECTS: "credential.password.v1:" + accounts[0]!.email,
  OS_HUB_CREDENTIAL_SIGN_IN: "true", OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite",
};
for (const account of accounts) {
  const child = Bun.spawn([binary, "credential", "set", "--email", account.email, "--display-name", account.name], {
    env, stdin: new Blob([account.password]), stdout: "ignore", stderr: "inherit",
  });
  if (await child.exited !== 0) throw new Error("The Hub credential operator rejected " + account.email);
}
const hubLog = join(root, "hub.log");
const hub = Bun.spawn([binary], { env, stdin: "ignore", stdout: "inherit", stderr: Bun.file(hubLog) });
let browserHost: ReturnType<typeof Bun.spawn> | undefined;
let browser: ReturnType<typeof Bun.spawn> | undefined;
let browserRuntimeRoot: string | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => {
  browser?.kill(signal);
  browserHost?.kill(signal);
  hub.kill(signal);
});
try {
  const resource = authOnly ? "/auth/sessions/me" : "/readyz";
  const stallBound = authOnly ? LOCAL_READINESS_STALL_BOUND_MS : TRUSTED_CATALOG_READINESS_STALL_BOUND_MS;
  const bindingLine = /^\[(?:INFO|WARN)\] os-hub (?:booting|ready|listening) at (http:\/\/127\.0\.0\.1:[1-9]\d*)\b/mu;
  type HubReadiness = { artifactAuthority?: { ready: boolean }; features?: { openPlan?: boolean }; blockedBy?: unknown; startup?: unknown };
  let baseUrl: URL | undefined;
  let readiness: HubReadiness | undefined;
  let logBytes = -1;
  let progress: LocalHubReadinessProgressV1 | null = null;
  while (hub.exitCode === null) {
    const bytes = await stat(hubLog).then(file => file.size, () => 0);
    if (!baseUrl && bytes !== logBytes) {
      const address = bindingLine.exec(await readFile(hubLog, "utf8").catch(() => ""))?.[1];
      if (address) baseUrl = new URL(address);
    }
    logBytes = bytes;
    const response = baseUrl && await fetch(new URL(resource, baseUrl), { signal: AbortSignal.timeout(1000) }).catch(() => undefined);
    const body = !authOnly ? await response?.json().catch(() => undefined) as HubReadiness | undefined : undefined;
    if (response?.ok && body) {
      readiness = body;
      break;
    }
    if (authOnly && (response?.ok || response?.status === 401)) {
      const facts = await fetch(new URL("/readyz", baseUrl), { signal: AbortSignal.timeout(1000) });
      readiness = await facts.json();
      break;
    }
    try {
      progress = advanceLocalHubReadinessProgressV1(progress, JSON.stringify([logBytes, response?.status, body?.blockedBy, body?.startup]), Date.now(), stallBound);
    } catch (error) {
      throw new Error(`The isolated Hub stalled while serving ${resource}. See ${hubLog}`, { cause: error });
    }
    await Bun.sleep(250);
  }
  if (!baseUrl || !readiness) throw new Error(`The isolated Hub did not report ${resource}. See ${hubLog}`);
  if (!authOnly && (readiness.artifactAuthority?.ready !== true || readiness.features?.openPlan !== true)) {
    throw new Error("The isolated Hub did not admit the published document catalog");
  }
  const origin = baseUrl.origin;
  const tokens = await Promise.all(accounts.map(account =>
    hubProbeSignIn(origin, account.email, account.password, "pdf-peer-" + account.name.toLowerCase())));
  if (tokens.some(token => !token) || tokens[0] === tokens[1]) throw new Error("Both test humans must own distinct authenticated sessions");
  const authentication = join(root, "auth.json");
  await writeFile(authentication, JSON.stringify({ generation, authenticatedUsers: accounts.length, readiness }, null, 2));
  console.log(`Connected PDF Hub authentication: ${authentication}`);
  if (!authOnly) {
    const ready = join(root, "browser-url");
    const runtimeBase = machinePathV1(repositoryRoot, ".cache/b/p/m");
    await mkdir(runtimeBase, { recursive: true });
    browserRuntimeRoot = await mkdtemp(join(runtimeBase, "p-"));
    const runtime = connectedRuntimePaths(browserRuntimeRoot);
    const connectedEnv = {
      ...env,
      PDF_CONNECTED_HUB_URL: origin,
      PDF_CONNECTED_ASSETS_ROOT: activationRoot,
      S_AGENT_BRIDGE_DIR: runtime.bridge,
    };
    browserHost = Bun.spawn([process.execPath, join(import.meta.dir, "serve-pdf-native.ts")], {
      cwd: codeRoot, stdin: "ignore", stdout: Bun.file(join(root, "vite.log")), stderr: Bun.file(join(root, "vite.log.err")),
      env: { ...connectedEnv, S_OS_PORT: "0", PDF_HOST_READY: ready, S_DATA_DIR: runtime.data, SEMIO_VITE_CACHE_DIRECTORY: runtime.vite },
    });
    let address = "";
    for (const deadline = Date.now() + 300_000; !address && browserHost.exitCode === null && Date.now() < deadline; await Bun.sleep(250)) {
      const candidate = await readFile(ready, "utf8").catch(() => "");
      if (/^http:\/\/127\.0\.0\.1:[1-9]\d*\/$/u.test(candidate)) address = candidate;
    }
    if (!address) throw new Error(`The connected browser host did not report a loopback address. See ${join(root, "vite.log.err")}`);
    const output = join(basename(root), "evidence");
    browser = Bun.spawn(["repo", "capacity", "run", "--class=interactive", "--memory=3072", "--", process.execPath, "--cwd", codeRoot, join(import.meta.dir, "probe-connected-pdf-peers.ts")], {
      cwd: repositoryRoot, stdin: "ignore", stdout: "inherit", stderr: "inherit",
      env: scriptInvocationEnvironment(invocation, {
        ...connectedEnv,
        PDF_PANE_URL: address,
        PDF_JOURNEY_OUT: output,
        ...Object.fromEntries(accounts.flatMap((account, index) => [
          [`SEMIO_TWO_HUMAN_USER${index + 1}_EMAIL`, account.email],
          [`SEMIO_TWO_HUMAN_USER${index + 1}_PASSWORD`, account.password],
        ])),
      }),
    });
    if (await browser.exited !== 0) throw new Error("The authenticated PDF browser journey failed");
    console.log(`Connected PDF report: ${join(dir, output, "connected-pdf-peers.json")}`);
  }
} finally {
  const children = [browser, browserHost, hub].filter(child => child !== undefined);
  for (const child of children) if (child.exitCode === null) child.kill();
  await Promise.all(children.map(child => child.exited));
  if (browserRuntimeRoot) await rm(browserRuntimeRoot, { recursive: true, force: true });
}
});
