import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import { createExtensionStore, packExtensionPackage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import extensionArchive from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/📦️archive.json" with { type: "json" };
import cases from "./extension-store-publication.cases.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const script = fileURLToPath(import.meta.url);
const argument = (name: string) => Bun.argv.find(value => value.startsWith(`--${name}=`))?.split("=").slice(1).join("=");

async function waitFor(predicate: () => boolean): Promise<void> {
  const deadline = performance.now() + 5000;
  while (!predicate()) {
    assert(performance.now() < deadline, "Timed out waiting for fixture publication barrier");
    await Bun.sleep(10);
  }
}

async function worker(root: string, owner: string, slot: string): Promise<void> {
  const store = createExtensionStore({ installRoot: root, repoRoot: workspace, materializer: async input => {
    writeFileSync(join(input.outDir, "bridge.js"), "export {};");
    writeFileSync(join(root, `ready-${slot}`), "");
    await waitFor(() => existsSync(join(root, "publish")));
    return { moduleUrl: `${input.moduleDirectoryUrl}/bridge.js` };
  } });
  const manifest = { ...extensionArchive.manifest, extensionId: owner, directoryName: `🧩️${owner}` };
  const packed = packExtensionPackage(extensionPackageFixtureV1({ manifest }));
  try {
    const receipt = await store.installFromBytes(packed);
    console.log(JSON.stringify({ kind: "installed", owner, receipt }));
  } catch (error) {
    if (!(error instanceof Error) || !error.message.includes("conflicts with a sibling emoji")) throw error;
    console.log(JSON.stringify({ kind: "conflict", owner }));
  }
}

if (argument("store")) {
  await worker(argument("store")!, argument("owner")!, argument("slot")!);
} else {
  for (const row of cases) {
    const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "xl-"));
    const db = new Database(":memory:");
    const children = row.owners.map((owner, slot) => Bun.spawn(["repo", script, `--store=${root}`, `--owner=${owner}`, `--slot=${slot}`, "--language=en"], { cwd: workspace, stdout: "pipe", stderr: "inherit" }));
    try {
      await waitFor(() => row.owners.every((_, slot) => existsSync(join(root, `ready-${slot}`))));
      writeFileSync(join(root, "publish"), "");
      const outcomes = await Promise.all(children.map(async child => {
        const output = await new Response(child.stdout).text();
        assert.equal(await child.exited, 0, output);
        return JSON.parse(output.trim().split("\n").at(-1)!);
      }));
      const installed = outcomes.filter(outcome => outcome.kind === "installed");
      db.exec("create table claims (emoji text primary key, owner text unique)");
      const claim = db.query("insert into claims values ('🧩', ?) on conflict (emoji) do update set owner = excluded.owner where claims.owner = excluded.owner returning owner");
      const sqlAccepts = row.owners.filter(owner => claim.get(owner) !== null).length;
      assert.equal(installed.length, sqlAccepts, row.name);
      assert.equal(installed.length, row.accepts, row.name);
      const store = createExtensionStore({ installRoot: root, repoRoot: workspace, materializer: async () => { throw Error("claimed generation must already exist"); } });
      assert.deepEqual(await store.listInstalled(), [installed[0].receipt]);
      for (const winner of installed) assert.deepEqual(winner.receipt, installed[0].receipt);
      console.log(`Passed ${row.name}`);
    } finally {
      for (const child of children) if (child.exitCode === null) child.kill();
      await Promise.all(children.map(child => child.exited));
      db.close();
      rmSync(root, { recursive: true, force: true });
    }
  }
}
