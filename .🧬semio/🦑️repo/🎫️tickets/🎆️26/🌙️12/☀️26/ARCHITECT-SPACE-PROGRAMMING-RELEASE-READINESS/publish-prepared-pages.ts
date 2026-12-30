import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { setTimeout } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { architectBrowserDescriptorRunV1, architectSealedSnapshotV1, optimizerOnlyProofSnapshotV1 } from "./browser-describe-receipt.ts";
import { programmingPagesGeneratedV1 as generated, preparedProgrammingCohortV1 } from "./prepared-pages.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const cwd = resolve(ticket, "../../../../../../..");
const receiptId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
export type Receipt = {
  command: string;
  state: string;
  exitCode?: number;
  id?: string;
  firstFailure?: { task?: string; line: string };
  terminator?: { by?: string; trigger?: string; megabytes?: number; grantMegabytes?: number };
};

/** 🧾 Requires an owned, successful terminal managed run. */
export function requireFinishedV1(receipt: Receipt, command: (value: string) => boolean): void {
  assert.ok(command(receipt.command), "Unexpected managed run command.");
  if (receipt.state !== "finished" || receipt.exitCode !== 0) {
    const prefix = receipt.id ?? "Managed run";
    const failure = receipt.firstFailure;
    if (failure?.line) {
      const task = failure.task ? ` in ${failure.task}` : "";
      throw new Error(`${prefix} failed${task}: ${failure.line.split(/\r?\n/u, 1)[0]!.slice(0, 400)}`);
    }
    const terminator = receipt.terminator;
    if (receipt.state === "failed" && terminator?.by === "warden") {
      const { trigger, megabytes, grantMegabytes } = terminator;
      const details: string[] = [];
      if (typeof trigger === "string" && /^[a-z][a-z-]{0,39}$/u.test(trigger)) details.push(trigger);
      if (typeof megabytes === "number" && Number.isSafeInteger(megabytes) && megabytes > 0 &&
          typeof grantMegabytes === "number" && Number.isSafeInteger(grantMegabytes) && grantMegabytes > 0) {
        details.push(`${megabytes} MB used on a ${grantMegabytes} MB grant`);
      }
      const reason = details.length ? ` (${details.join(", ")})` : "";
      throw new Error(`${prefix} canceled by the host memory guard${reason}.`);
    }
  }
  assert.equal(receipt.state, "finished", "Managed run did not finish.");
  assert.equal(receipt.exitCode, 0, "Managed run failed.");
}

/** 🔎 Selects the unique exact producer receipt emitted by preparation. */
export function producerReceiptV1(records: Array<{ id: string; receipt: Receipt; output: string }>, generated: string, directory: string): string {
  const matching = records.filter(row => {
    try { return preparedProgrammingCohortV1(row.receipt.command, row.output, generated).directory === directory; }
    catch { return false; }
  });
  assert.equal(matching.length, 1, "Expected exactly one preparation receipt.");
  assert.match(matching[0]!.id, receiptId);
  requireFinishedV1(matching[0]!.receipt, () => true);
  return matching[0]!.id;
}

/** 📁 Reserves a short parent and leaves the CLI-owned export and staging paths absent. */
export async function createPreparationDirectoryV1(parent: string): Promise<string> {
  await mkdir(parent, { recursive: true });
  for (const suffix of "0123456789abcdefghijklmnopqrstuvwxyz") {
    const directory = join(parent, "p" + suffix);
    try {
      await mkdir(directory);
      return join(directory, "e");
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
  }
  throw new Error("No short Programming preparation directory is available.");
}

/** 🎯 Keeps optimized production verification as the default gate for a single owned descriptor. */
export function preparedPublicationSelectionV1(args: readonly string[]): { describe: string; gate: "production" | "proof" | "proof-then-production" } {
  const [describe, gate = "production", ...extra] = args;
  assert.ok(describe && receiptId.test(describe) && extra.length === 0, "Pass one Architect browser descriptor receipt and an optional publication gate.");
  assert.ok(gate === "production" || gate === "proof" || gate === "proof-then-production", "Select production, proof or proof-then-production.");
  return { describe, gate };
}

if (import.meta.main) {
  let { describe, gate } = preparedPublicationSelectionV1(process.argv.slice(2));
  const env: NodeJS.ProcessEnv = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_MODE: "release" };
  delete env.SEMIO_HOST_CAPACITY;
  delete env.SEMIO_RUN_ID;
  delete env.SEMIO_RUN_DIRECTORY;
  delete env.SEMIO_COMPILER_CHILD_REBIRTH;
  const controller = new AbortController();
  process.once("SIGINT", () => controller.abort());
  process.once("SIGTERM", () => controller.abort());
  const read = async (id: string): Promise<Receipt> => {
    const child = Bun.spawn(["repo", "run-record", "show", id, "--json"], { cwd, env, stdout: "pipe", stderr: "inherit", signal: controller.signal });
    const output = await new Response(child.stdout).text();
    assert.equal(await child.exited, 0, "Could not read managed run receipt.");
    return JSON.parse(output) as Receipt;
  };
  const runOutput = (id: string) => readFile(join(cwd, ".cache", "f", "runs", id, "output.log"), "utf8");
  const streamManaged = async (args: string[], environment = env) => {
    const child = Bun.spawn(["repo", ...args], { cwd, env: environment, stdout: "pipe", stderr: "pipe", signal: controller.signal });
    const ids = new Set<string>();
    const drain = async (input: ReadableStream<Uint8Array>, emit: (chunk: string) => void) => {
      let pending = "";
      const line = (text: string) => {
        const match = /^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log/u.exec(text);
        if (match) ids.add(match[1]!);
      };
      for await (const chunk of input.pipeThrough(new TextDecoderStream())) {
        emit(chunk);
        const lines = (pending + chunk).split("\n");
        pending = lines.pop() ?? "";
        lines.forEach(line);
      }
      line(pending);
    };
    await Promise.all([drain(child.stdout, chunk => process.stdout.write(chunk)), drain(child.stderr, chunk => process.stderr.write(chunk))]);
    return { exitCode: await child.exited, ids: [...ids] };
  };
  let browser = await read(describe);
  assert.ok(architectBrowserDescriptorRunV1(browser.command), "The receipt must belong to the Architect browser descriptor command.");
  while (browser.state === "running") {
    console.log(`Waiting for Architect descriptor ${describe}.`);
    await setTimeout(30_000, undefined, { signal: controller.signal });
    browser = await read(describe);
  }
  if (gate === "proof-then-production" && browser.state === "failed") {
    const source = optimizerOnlyProofSnapshotV1(browser, await runOutput(describe));
    if (source) {
      console.log(`Optimizer byte admission refused ${describe}. Retrying the same sealed source for proof publication.`);
      const args = ["tools", "exec", "--light", "repo", "--", "dev", "browser-describe", "architect", `--snapshot-root=${source.root}`];
      const retry = await streamManaged(args, { ...env, SEMIO_WASM_OPT: "0" });
      const receipts = await Promise.all(retry.ids.map(async id => ({ id, record: await read(id) })));
      const expected = ["repo", ...args].join(" ");
      const exact = receipts.filter(row => row.record.command === expected);
      assert.equal(exact.length, 1, "Expected exactly one exact-snapshot proof descriptor.");
      const witness = exact[0]!;
      requireFinishedV1(witness.record, architectBrowserDescriptorRunV1);
      assert.equal(retry.exitCode, 0, "Exact-snapshot proof descriptor failed.");
      assert.deepEqual(architectSealedSnapshotV1(await runOutput(witness.id)), source, "The proof descriptor used a different frozen source.");
      describe = witness.id;
      browser = witness.record;
      gate = "proof";
    }
  }
  requireFinishedV1(browser, architectBrowserDescriptorRunV1);
  const directory = await createPreparationDirectoryV1(generated);
  const prepare = await streamManaged(["tools", "exec", "--light", "repo", "--", "./📜️script.ts", "site", "programming", "prepare", directory, "--small-heap"]);
  assert.equal(prepare.exitCode, 0, "Programming preparation failed.");
  const records = await Promise.all(prepare.ids.map(async id => ({ id, receipt: await read(id), output: await runOutput(id) })));
  const producer = producerReceiptV1(records, generated, directory);
  console.log(`Publishing descriptor ${describe} from preparation ${producer}.`);
  const publish = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "run", join(ticket, "publish-pages.ts"), describe, gate, "--prepared", producer], { cwd, env, stdout: "inherit", stderr: "inherit", signal: controller.signal });
  assert.equal(await publish.exited, 0, "Pages verification and publication failed.");
}
