/** 🔁️ Subject adapter of the generation-publication case: real holder processes, the real lease directory and the real head of the component model.
 *
 * @see ./🥒️.feature
 * @see ../../🧭️head/🟦️.ts
 * @see ../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { strict as assert } from "node:assert";
import { type ChildProcessByStdio, spawn } from "node:child_process";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import type { Readable, Writable } from "node:stream";
import { fileURLToPath } from "node:url";
import { stageArtifacts } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import { componentModelGenerationPathV1, componentModelGenerationV1, componentModelLayoutV1 } from "../../📋️contract/🟦️.ts";
import { promoteComponentModelGenerationV1, readComponentModelHeadFileV1, resolveComponentModelRequestV1 } from "../../🧭️head/🟦️.ts";

const VECTORS = "shared://🔁️generation-publication/🔣️.json";
const LEASES = fileURLToPath(new URL("../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts", import.meta.url));
const HOLDER = `import {acquireResourceLease} from ${JSON.stringify(LEASES)};
const [directory,resource]=process.argv.slice(2);
const lease=await acquireResourceLease({directory,resource,mode:"shared",signal:new AbortController().signal});
process.stdout.write("READY\\n");
for await (const _ of process.stdin) {}
lease.release();`;

type Id = "n" | "m" | "o";
type Vectors = {
  readonly intent: unknown;
  readonly owner: string;
  readonly generations: Readonly<Record<Id, { readonly receipt: string; readonly files: Readonly<Record<string, string>> }>>;
  readonly publicationMilliseconds: number;
  readonly blockedMilliseconds: number;
};
type Holder = ChildProcessByStdio<Writable, Readable, null>;

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🚪️ Lets a holder process leave and waits until it has. */
async function release(child: Holder): Promise<void> {
  if (child.exitCode !== null) return;
  const exited = new Promise<void>((resolve) => child.once("exit", () => resolve()));
  child.stdin.end();
  await exited;
}

/** 🏠️ One sandbox: a lease directory, a products root and live holder processes standing in for long-lived readers. */
function sandbox(fixture: Vectors) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "cg-")));
  const leases = join(root, "l"), products = join(root, "p"), source = join(root, "s"), program = join(root, "holder.ts");
  const holders: Holder[] = [];
  for (const directory of [leases, products, source]) mkdirSync(directory);
  writeFileSync(program, HOLDER);
  const layout = componentModelLayoutV1(products, fixture.intent);
  const name = (id: Id) => componentModelGenerationV1({ receipt: Buffer.from(fixture.generations[id].receipt), sources: Buffer.from(fixture.generations[id].receipt), contract: Buffer.from(fixture.generations[id].receipt) });
  const path = (id: Id) => componentModelGenerationPathV1(layout, name(id));
  const options = () => ({ leaseDirectory: leases, signal: AbortSignal.timeout(fixture.publicationMilliseconds) });
  const files = (id: Id, directory: string) => new Map(Object.entries(fixture.generations[id].files).map(([file, text], index) => {
    const target = join(directory, `${id}-${index}`);
    writeFileSync(target, text);
    return [file, target] as const;
  }));
  const stage = (id: Id) => stageArtifacts(path(id), fixture.owner, files(id, source), { ...options(), immutable: true, timeoutMs: fixture.publicationMilliseconds });
  const publish = async (id: Id) => {
    await stage(id);
    return promoteComponentModelGenerationV1(layout, name(id), options());
  };
  const read = async () => {
    const request = await resolveComponentModelRequestV1(products, fixture.intent);
    const child = spawn(process.execPath, [program, leases, `artifact:${request.path}`], { stdio: ["pipe", "pipe", "inherit"] }) as Holder;
    const first = await new Promise<string>((resolve, reject) => {
      child.stdout.once("data", (chunk: Buffer) => resolve(chunk.toString("utf8")));
      child.once("error", reject);
      child.once("exit", () => reject(new Error("the holder left before it held the lease")));
    });
    assert.equal(first, "READY\n");
    holders.push(child);
    return { request, release: () => release(child) };
  };
  const dispose = async () => {
    for (const child of holders) await release(child);
    rmSync(root, { recursive: true, force: true });
  };
  return { layout, products, leases, name, path, options, stage, publish, read, files, dispose };
}

/** 🚨️ The incident: a reader of N must not delay N+1; the new reader sees N+1. */
async function readerDoesNotBlock(ctx: AdapterContext) {
  const fixture = vectors(ctx), box = sandbox(fixture);
  try {
    await box.publish("n");
    const held = await box.read();
    assert.equal(held.request.path, box.path("n"));
    const started = Date.now(), outcome = await box.publish("m"), elapsed = Date.now() - started;
    assert.ok(elapsed < fixture.publicationMilliseconds, `the publication waited ${elapsed} ms for the reader`);
    assert.equal((await readComponentModelHeadFileV1(box.layout.head))?.generation, box.name("m"));
    assert.deepEqual(outcome.held, [box.name("n")]);
    assert.deepEqual(outcome.head.previous, [box.name("n")]);
    const bytesOfN = readFileSync(join(box.path("n"), "📦️component.wasm"), "utf8"), next = await resolveComponentModelRequestV1(box.products, fixture.intent);
    assert.equal(next.path, box.path("m"));
    const bytesOfM = readFileSync(join(box.path("m"), "📦️component.wasm"), "utf8");
    await held.release();
    return { projection: { completedWithinBudget: true, held: outcome.held, ledger: outcome.head.previous, head: box.name("m"), bytesOfN, bytesOfM, nextReaderSees: basename(next.path) } };
  } finally {
    await box.dispose();
  }
}

/** 🧹️ The ledger: a held generation survives its supersession and is reclaimed by the first publication after its holder left. */
async function holderLeaves(ctx: AdapterContext) {
  const fixture = vectors(ctx), box = sandbox(fixture);
  try {
    await box.publish("n");
    const held = await box.read();
    await box.publish("m");
    assert.ok(existsSync(box.path("n")));
    await held.release();
    const outcome = await box.publish("o");
    assert.deepEqual([...outcome.retired].sort(), [box.name("m"), box.name("n")].sort());
    assert.deepEqual(outcome.head.previous, []);
    const remaining = readdirSync(box.layout.directory).filter((entry) => !entry.startsWith("head")).sort();
    assert.deepEqual(remaining, [box.name("o")]);
    return { projection: { retired: [...outcome.retired].sort(), ledger: outcome.head.previous, remaining } };
  } finally {
    await box.dispose();
  }
}

/** ♻️ The same bytes published again are reused in place under the shared lease, while the exclusive path stays blocked. */
async function republication(ctx: AdapterContext) {
  const fixture = vectors(ctx), box = sandbox(fixture);
  try {
    await box.publish("n");
    const held = await box.read(), file = join(box.path("n"), "📦️component.wasm"), before = lstatSync(file);
    const started = Date.now();
    await box.stage("n");
    const elapsed = Date.now() - started, after = lstatSync(file);
    assert.ok(elapsed < fixture.publicationMilliseconds, `the republication waited ${elapsed} ms for the reader`);
    assert.equal(after.ino, before.ino);
    assert.equal(after.mtimeMs, before.mtimeMs);
    const signal = AbortSignal.timeout(fixture.blockedMilliseconds);
    const blocked = await stageArtifacts(box.path("n"), fixture.owner, box.files("n", box.leases), { leaseDirectory: box.leases, signal }).then(() => false, () => true);
    assert.ok(blocked && signal.aborted, "the exclusive path was not blocked by the reader");
    await held.release();
    return { projection: { reusedInPlace: after.ino === before.ino && after.mtimeMs === before.mtimeMs, completedWithinBudget: true, exclusivePathBlocked: blocked } };
  } finally {
    await box.dispose();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "reader-does-not-block-publication": { subject: readerDoesNotBlock },
    "holder-leaves-and-ledger-empties": { subject: holderLeaves },
    "identical-republication-reuses-in-place": { subject: republication },
  },
});
