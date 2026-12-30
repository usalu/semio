import assert from "node:assert/strict";
import { architectBrowserDescriptorRunV1 } from "./browser-describe-receipt.ts";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { setTimeout } from "node:timers/promises";

const ticket = dirname(fileURLToPath(import.meta.url));
const cwd = resolve(ticket, "../../../../../../..");
const env: NodeJS.ProcessEnv = { ...process.env, SEMIO_LANGUAGE: "en" };
delete env.SEMIO_HOST_CAPACITY;
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;
delete env.SEMIO_COMPILER_CHILD_REBIRTH;
const controller = new AbortController();
process.once("SIGINT", () => controller.abort());
process.once("SIGTERM", () => controller.abort());
const receiptId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/;
type Receipt = { command: string; state: string; exitCode?: number };

async function read(id: string): Promise<Receipt> {
  const child = Bun.spawn(["repo", "run-record", "show", id, "--json"], { cwd, env, stdout: "pipe", stderr: "inherit", signal: controller.signal });
  const result = await new Response(child.stdout).json() as Receipt;
  assert.equal(await child.exited, 0, "Could not read the previous run receipt.");
  return result;
}

const { positionals: [previous, publication, ...rest], values } = parseArgs({
  args: process.argv.slice(2), allowPositionals: true,
  options: { "browser-describe": { type: "boolean" }, "snapshot-root": { type: "string" }, "after-rebirth": { type: "string" }, after: { type: "string", multiple: true } },
});
assert.equal(rest.length, 0, "Pass exactly one previous descriptor and one publisher receipt.");
const direct = values["browser-describe"] === true;
const snapshot = values["snapshot-root"];
const rebirth = values["after-rebirth"];
const prerequisites = values.after ?? [];
assert.ok(!snapshot || direct && isAbsolute(snapshot) && !/\s/u.test(snapshot), "The retained snapshot requires the direct browser descriptor route and an absolute managed path.");
assert.ok(!rebirth || snapshot && receiptId.test(rebirth), "The compiler recovery prerequisite requires a retained snapshot and run receipt.");
assert.ok(prerequisites.every(id => receiptId.test(id)), "Every auxiliary prerequisite must be a managed run receipt.");
if (direct) {
  delete env.SEMIO_BUILD_TOOL;
  env.SEMIO_BUILD_MODE = "release";
  env.SEMIO_OFFLOAD ??= "auto";
}
assert.ok(previous && receiptId.test(previous));
assert.ok(publication && receiptId.test(publication));
const previousCommand = (await read(previous)).command;
assert.ok(architectBrowserDescriptorRunV1(previousCommand), "The previous receipt must be an owned Architect descriptor run.");
assert.ok(!snapshot || previousCommand.split(" ").includes("--snapshot-root=" + snapshot), "The continuation must preserve the previous retained source.");
if (rebirth) {
  let recovered = await read(rebirth);
  assert.ok(recovered.command.split(" ").at(-1)?.endsWith("/watch-compiler-rebirth.ts"), "The compiler recovery prerequisite must be the owned watch.");
  while (recovered.state === "running") {
    await setTimeout(30_000, undefined, { signal: controller.signal });
    recovered = await read(rebirth);
  }
  assert.ok(recovered.state === "finished" && recovered.exitCode === 0, "Managed compiler recovery has to verify the funded image before recompilation.");
}
assert.ok((await read(publication)).command.includes(`publish-pages.ts ${previous}`), "The previous publisher must belong to this descriptor receipt.");
for (const id of [previous, publication]) {
  while ((await read(id)).state === "running") await setTimeout(30_000, undefined, { signal: controller.signal });
}

const command = direct
  ? ["repo", "tools", "exec", "--light", "repo", "--", "dev", "browser-describe", "architect", ...(snapshot ? ["--snapshot-root=" + snapshot] : [])]
  : ["repo", "--tool=semio", "--workers=off", "run", "workspace:components:release", "--exclude-dependencies", "--parallel=1", "--language=en", "--", "describe", "architect", "--profile", "release", "--facet", "browser"];
const child = Bun.spawn(command, { cwd, env, stdout: "pipe", stderr: "pipe", signal: controller.signal });
const candidates = new Set<string>();
async function stream(input: ReadableStream<Uint8Array>, emit: (text: string) => void) {
  let pending = "";
  for await (const chunk of input.pipeThrough(new TextDecoderStream())) {
    emit(chunk);
    pending += chunk;
    const lines = pending.split("\n");
    pending = lines.pop() ?? "";
    for (const line of lines) {
      const match = line.match(/^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log/);
      if (match) candidates.add(match[1]);
    }
  }
}
await Promise.all([stream(child.stdout, chunk => process.stdout.write(chunk)), stream(child.stderr, chunk => process.stderr.write(chunk))]);
assert.equal(await child.exited, 0, "Current Architect descriptor build failed.");
let successful: string | undefined;
for (const candidate of candidates) {
  const record = await read(candidate);
  if (architectBrowserDescriptorRunV1(record.command) && (!snapshot || record.command.split(" ").includes("--snapshot-root=" + snapshot)) && record.state === "finished" && record.exitCode === 0) {
    successful = candidate;
    break;
  }
}
assert.ok(successful, "No successful receipt for the current Architect build.");
const publish = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "run", join(ticket, "publish-pages.ts"), successful, ...(snapshot ? ["proof-then-production", "--published-components"] : ["production"]), ...prerequisites.flatMap(id => ["--after", id])], { cwd, env, stdout: "inherit", stderr: "inherit", signal: controller.signal });
assert.equal(await publish.exited, 0, "Current Pages verification and publication failed.");
