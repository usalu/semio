import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { verifyLoadOwner } from "./fem-load-browser-lifecycle";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", "nodal-force-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receipt);
  const identity = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(identity.wasmSha256)) throw Error("Missing component receipt");
  return identity.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-nodal-force-lifecycle.json"), "utf8"));
const model = fixture[dimension];
const row = (dof: string, node: string) => new RegExp("^" + dof + " [^@]+ @ " + node + "(?:\\s|$)");
const steps: string[] = [];
const observations: unknown[] = [];

const keys = {
  owner: ["Load Case", "load.case"],
  node: ["Node", "load.node"],
  dof: [/^(?:DOF|Dof|Degree of Freedom|Direction)$/, "load.dof"],
  force: ["Value (N)", "load.value"],
} as const;

async function field(key: keyof typeof keys) {
  const [label, id] = keys[key];
  const result = await ctx.field(label, [id]);
  if (!result) throw Error("Missing load field " + id);
  return result;
}

async function selectChoice(key: "owner" | "node" | "dof", name: string) {
  const result = await ctx.chooseOption((await field(key)).loc, new RegExp("^" + name + "(?:\\s|$)"));
  if (!result.ok) throw Error("Could not select " + name + " for " + key + ": " + JSON.stringify(result.options));
}

async function state(stage: string, owner: string, node: string, dof: string, force: number) {
  let actual;
  const settled = await ctx.until(async () => {
    const id = (await ctx.selection()).id;
    if (id !== model.id) { actual = { id }; return false; }
    const [currentOwner, currentNode, currentDof, currentForce] = await Promise.all(
      (["owner", "node", "dof", "force"] as const).map(async key => ((await ctx.readField(await field(key))) as string).trim()),
    );
    actual = { id, owner: currentOwner, node: currentNode, dof: currentDof, force: currentForce };
    return currentOwner === owner && new RegExp("^" + node + "(?:\\s|$)").test(currentNode) && currentDof === dof && currentForce !== "" && Number(currentForce) === force;
  }, 15_000, 120);
  observations.push({ stage, actual });
  if (settled < 0) throw Error(stage + " observed " + JSON.stringify(actual) + " instead of " + JSON.stringify({ owner, node, dof, force }));
  steps.push(stage);
}

async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.workbench();
  await verifyLoadOwner(ctx, row(model.dof, model.node), fixture.source, model.id);
  await state("initial nodal force", fixture.source, model.node, model.dof, model.force);
  await ctx.setField(await field("force"), model.editedForce);
  await state("edited exact force", fixture.source, model.node, model.dof, model.editedForce);
  await selectChoice("dof", fixture.dofAfter);
  await state("changed the force direction", fixture.source, model.node, fixture.dofAfter, model.editedForce);
  await selectChoice("node", model.newNode);
  await state("retargeted the force to another node", fixture.source, model.newNode, fixture.dofAfter, model.editedForce);
  await selectChoice("owner", fixture.destination);
  await state("moved the force without losing selection", fixture.destination, model.newNode, fixture.dofAfter, model.editedForce);
  await history("Undo");
  await state("Undo restored the source case and selection", fixture.source, model.newNode, fixture.dofAfter, model.editedForce);
  await history("Redo");
  await state("Redo restored the destination case and selection", fixture.destination, model.newNode, fixture.dofAfter, model.editedForce);
  const finalRow = row(fixture.dofAfter, model.newNode);
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  if (await ctx.until(async () => await ctx.rowLoc(finalRow).count() === 0 && (await ctx.selection()).id !== model.id, 15_000, 120) < 0) throw Error("The authored force should disappear and release selection");
  steps.push("deleted the force");
  await history("Undo");
  await verifyLoadOwner(ctx, finalRow, fixture.destination, model.id);
  await state("Undo restored the force identity and all authored fields", fixture.destination, model.newNode, fixture.dofAfter, model.editedForce);
  if (await digest() !== wasmSha256) throw Error("Serving component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, wasmSha256, steps, observations }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, wasmSha256, steps, observations, error: String(error) }, null, 2));
  await ctx.shot("nodal-force-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
