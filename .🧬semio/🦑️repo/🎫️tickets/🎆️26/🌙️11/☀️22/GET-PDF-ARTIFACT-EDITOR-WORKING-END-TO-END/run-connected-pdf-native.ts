import { randomBytes } from "node:crypto";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { hubProbeSignIn } from "@semio-tech/framework-os/modules/directory/testkit/client-probe";
import { hubSeedTrustedCatalog } from "../../../../../../../🌎️hub/🤝️integration-harness/🟦️.ts";

/** 🏠️ Runs the genuine Hub and PDF connected probe with private test data and credentials. */
const dir = join(import.meta.dir, "🗑️generated");
const authOnly = process.argv[2] === "--auth-only";
if (process.argv.length > 3 || (process.argv[2] && !authOnly)) throw new Error("Expected no argument or --auth-only");
const root = await mkdtemp(join(dir, "hub-local-"));
const baseUrl = new URL((await readFile(join(dir, "connected-hub-planned-url"), "utf8")).trim());
if (baseUrl.protocol !== "http:" || baseUrl.hostname !== "127.0.0.1" || !baseUrl.port) throw new Error("Expected an isolated HTTP loopback Hub");
const executable = (name: string) => join(dir, "native-target/registration/t/debug", name + (process.platform === "win32" ? ".exe" : ""));
const binary = process.env.PDF_CONNECTED_HUB_BIN ?? executable("os-hub");
const accounts = ["Ada", "Lin"].map(name => ({
  name, email: name.toLowerCase() + "@pdf-peer.invalid", password: randomBytes(24).toString("base64url"),
}));
const catalogSource = process.env.PDF_CONNECTED_CATALOG_ROOT;
const generation = catalogSource ? hubSeedTrustedCatalog(catalogSource, root) : undefined;
if (!authOnly && !generation) throw new Error("The connected PDF journey requires a published trusted catalog");
const env = {
  ...process.env,
  OS_HUB_MODE: "production", OS_HUB_BIND: baseUrl.hostname, OS_HUB_PORT: baseUrl.port,
  OS_HUB_DATA: root, OS_HUB_ADMIN_SUBJECTS: "credential.password.v1:" + accounts[0]!.email,
  OS_HUB_CREDENTIAL_SIGN_IN: "true", OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite",
};
for (const account of accounts) {
  const child = Bun.spawn([binary, "credential", "set", "--email", account.email, "--display-name", account.name], {
    env, stdin: new Blob([account.password]), stdout: "ignore", stderr: "inherit",
  });
  if (await child.exited !== 0) throw new Error("The Hub credential operator rejected " + account.email);
}
const hub = Bun.spawn([binary], { env, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => hub.kill(signal));
try {
  const resource = authOnly ? "/auth/sessions/me" : "/readyz";
  const deadline = Date.now() + 120_000;
  let readiness: { artifactAuthority?: { ready: boolean }; features?: { openPlan?: boolean } } | undefined;
  while (hub.exitCode === null && Date.now() < deadline) {
    const response = await fetch(new URL(resource, baseUrl), { signal: AbortSignal.timeout(1000) }).catch(() => undefined);
    if (response?.ok || (authOnly && response?.status === 401)) {
      const facts = authOnly ? await fetch(new URL("/readyz", baseUrl), { signal: AbortSignal.timeout(1000) }) : response;
      readiness = await facts.json();
      break;
    }
    await Bun.sleep(250);
  }
  if (!readiness) throw new Error("The isolated Hub did not report " + resource);
  if (!authOnly && (readiness.artifactAuthority?.ready !== true || readiness.features?.openPlan !== true)) {
    throw new Error("The isolated Hub did not admit the published document catalog");
  }
  const tokens = await Promise.all(accounts.map(account =>
    hubProbeSignIn(baseUrl.origin, account.email, account.password, "pdf-peer-" + account.name.toLowerCase())));
  if (tokens.some(token => !token) || tokens[0] === tokens[1]) throw new Error("Both test humans must own distinct authenticated sessions");
  await writeFile(join(dir, "connected-native-hub-auth.json"), JSON.stringify({ generation, authenticatedUsers: accounts.length, readiness }, null, 2));
  if (!authOnly) {
    const browser = Bun.spawn(["repo", "./" + relative(process.cwd(), join(import.meta.dir, "probe-connected-pdf-peers.ts"))], {
      cwd: process.cwd(), stdin: "ignore", stdout: "inherit", stderr: "inherit",
      env: {
        ...env,
        PDF_CONNECTED_HUB_URL: baseUrl.origin,
        PDF_CONNECTED_ASSETS_ROOT: (await readFile(join(dir, "connected-activation-root"), "utf8")).trim(),
        PDF_PANE_URL: (await readFile(join(dir, "connected-browser-ready"), "utf8")).trim(),
        SEMIO_OS_MCP_BIN: process.env.SEMIO_OS_MCP_BIN ?? executable("semio-os-mcp"),
        S_AGENT_BRIDGE_DIR: join(dir, "connected-agent"),
        ...Object.fromEntries(accounts.flatMap((account, index) => [
          [`SEMIO_TWO_HUMAN_USER${index + 1}_EMAIL`, account.email],
          [`SEMIO_TWO_HUMAN_USER${index + 1}_PASSWORD`, account.password],
        ])),
      },
    });
    if (await browser.exited !== 0) throw new Error("The authenticated PDF browser journey failed");
  }
} finally {
  if (hub.exitCode === null) hub.kill();
  await hub.exited;
}
