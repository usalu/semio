import assert from "node:assert/strict";
import Ajv from "ajv";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🧫️vectors.json" with { type: "json" };
import { watchPackedLoadsV1 } from "../../🪟️notice/🟦️.ts";
import { isPackedDeferredLoadCommand, isPackedDeferredLoadEvent } from "../../📨️protocol/🟦️.ts";

test("scoped deferred notices preserve operation and attempt ownership", async () => {
  const ajv = new Ajv({ strict: true }), eventValid = ajv.compile({ ...schema, $ref: "#/$defs/PackedDeferredLoadEvent" }), commandValid = ajv.compile({ ...schema, $id: schema.$id + "-command", $ref: "#/$defs/PackedDeferredLoadCommand" });
  for (const event of Object.values(vectors.events)) { assert.ok(eventValid(event), ajv.errorsText(eventValid.errors)); assert.equal(isPackedDeferredLoadEvent(event), true); }
  for (const command of vectors.commands) { assert.ok(commandValid(command), ajv.errorsText(commandValid.errors)); assert.equal(isPackedDeferredLoadCommand(command), true); }
  const unicodeOperation = "💡".repeat(128);
  const unicodeEvent = { ...vectors.events.first, operationId: unicodeOperation };
  const unicodeCommand = { ...vectors.commands[0], operationId: unicodeOperation };
  assert.ok(eventValid(unicodeEvent) && isPackedDeferredLoadEvent(unicodeEvent));
  assert.ok(commandValid(unicodeCommand) && isPackedDeferredLoadCommand(unicodeCommand));
  assert.equal(eventValid({ ...vectors.events.paused, extra: true }), false);
  for (const invalid of [{ ...vectors.events.paused, extra: true }, { ...vectors.events.paused, code: "cancelled" }, { ...vectors.events.first, code: "network" }, { ...vectors.events.first, revision: -1 }, { ...vectors.events.first, operationId: "" }]) {
    assert.equal(isPackedDeferredLoadEvent(invalid), eventValid(invalid));
  }
  assert.equal(commandValid({ ...vectors.commands[0], attempt: -1 }), false);
  for (const invalid of [{ ...vectors.commands[0], attempt: -1 }, { ...vectors.commands[0], action: "reload" }, { ...vectors.commands[0], extra: true }]) assert.equal(isPackedDeferredLoadCommand(invalid), commandValid(invalid));
  const dom = new JSDOM('<!doctype html><html lang="de"><body><button id="origin">Origin</button></body></html>');
  const page = dom.window.document, origin = page.querySelector<HTMLButtonElement>("#origin")!;
  origin.focus();
  const scope = crypto.randomUUID(), worker = new BroadcastChannel(schema.$defs.PackedSitePolicyV1.const.channel + ":" + scope), commands: unknown[] = [];
  worker.onmessage = event => commands.push(event.data);
  let reloads = 0;
  const stop = watchPackedLoadsV1(page, () => { reloads++; }, scope);
  const deliver = async (value: unknown) => { worker.postMessage(value); await new Promise(resolve => setTimeout(resolve, 30)); };
  const row = (id: string) => page.querySelector<HTMLElement>(`[data-packed-operation="${id}"]`);
  const button = (id: string, action: string) => row(id)!.querySelector<HTMLButtonElement>(`[data-action="${action}"]`)!;
  try {
    await deliver(vectors.events.first);
    assert.equal(button("operation-a", "cancel").textContent, "Abbrechen");
    await deliver(vectors.events.paused);
    assert.equal(row("operation-a")!.querySelector('[role="alert"]')!.textContent, "Das Programm konnte nicht geladen werden. Bitte die Verbindung prüfen.");
    assert.equal(button("operation-a", "retry").textContent, "Erneut versuchen");
    button("operation-a", "retry").focus();
    button("operation-a", "retry").click();
    assert.equal(row("operation-a")!.querySelector('[role="status"]')!.textContent, "Warten auf das Programm…");
    assert.equal(button("operation-a", "dismiss").textContent, "Schließen");
    assert.equal(row("operation-a")!.querySelector('[data-action="retry"]'), null);
    await deliver(vectors.events.stale);
    await deliver(vectors.events.duplicate);
    assert.equal(button("operation-a", "dismiss").textContent, "Schließen");
    assert.deepEqual(commands, [vectors.commands[0]]);
    await deliver(vectors.events.second);
    await deliver(vectors.events.retrying);
    assert.equal(page.activeElement, button("operation-a", "cancel"));
    await deliver(vectors.events.repaused);
    button("operation-a", "cancel").click();
    button("operation-b", "cancel").click();
    await deliver(vectors.events.ready);
    assert.equal(page.activeElement, origin);
    await deliver(vectors.events.late);
    await deliver(vectors.events.cancelled);
    assert.equal(row("operation-a"), null);
    assert.equal(row("operation-b"), null);
    await deliver(vectors.events.failed);
    const failed = row("operation-c")!;
    assert.equal(failed.querySelector('[role="alert"]')!.textContent, "Dieser Browser konnte das Programm nicht vorbereiten.");
    assert.equal(button("operation-c", "cancel").hidden, true);
    assert.equal(failed.querySelector('[data-action="retry"]'), null);
    assert.equal(button("operation-c", "dismiss").textContent, "Schließen");
    button("operation-c", "dismiss").focus();
    button("operation-c", "dismiss").click();
    await deliver({ ...vectors.events.failed, revision: vectors.events.failed.revision + 1 });
    assert.equal(row("operation-c"), null);
    assert.equal(page.activeElement, origin);
    assert.deepEqual(commands, vectors.commands);
    assert.equal(reloads, 0);
  } finally { stop(); worker.close(); dom.window.close(); }
});

test("an English loading notice cancels only its current shared operation", async () => {
  const dom = new JSDOM('<!doctype html><html lang="en"><body></body></html>'), scope = crypto.randomUUID();
  const worker = new BroadcastChannel(schema.$defs.PackedSitePolicyV1.const.channel + ":" + scope), commands: unknown[] = [];
  worker.onmessage = event => commands.push(event.data);
  const stop = watchPackedLoadsV1(dom.window.document, () => { throw new Error("unexpected reload"); }, scope);
  try {
    worker.postMessage(vectors.events.first);
    await new Promise(resolve => setTimeout(resolve, 30));
    const root = dom.window.document.querySelector<HTMLElement>('[data-packed-operation="operation-a"]')!;
    assert.equal(root.querySelector('[role="status"]')!.textContent, "Loading");
    const cancel = root.querySelector<HTMLButtonElement>('[data-action="cancel"]')!;
    assert.equal(cancel.textContent, "Cancel");
    cancel.click();
    cancel.click();
    await new Promise(resolve => setTimeout(resolve, 30));
    assert.equal(root.querySelector('[role="status"]')!.textContent, "Waiting for the program…");
    assert.deepEqual(commands, [{ ...vectors.commands[0], action: "cancel" }]);
  } finally { stop(); worker.close(); dom.window.close(); }
});


test("dismissing a pending retry returns focus and later progress can reopen", async () => {
  const dom=new JSDOM('<!doctype html><html lang="en"><body><button id="origin">Origin</button></body></html>'),page=dom.window.document,origin=page.querySelector<HTMLButtonElement>("#origin")!,scope=crypto.randomUUID();
  const worker=new BroadcastChannel(schema.$defs.PackedSitePolicyV1.const.channel+":"+scope),commands:unknown[]=[];worker.onmessage=event=>commands.push(event.data);
  const stop=watchPackedLoadsV1(page,()=>{throw new Error("unexpected reload");},scope);
  const deliver=async(value:unknown)=>{worker.postMessage(value);await new Promise(resolve=>setTimeout(resolve,30));};
  try {
    origin.focus();await deliver(vectors.events.paused);
    const retry=page.querySelector<HTMLButtonElement>('[data-action="retry"]')!;retry.focus();retry.click();
    const dismiss=page.querySelector<HTMLButtonElement>('[data-action="dismiss"]')!;assert.equal(page.activeElement,dismiss);dismiss.click();
    assert.equal(page.querySelector('[data-packed-operation="operation-a"]'),null);assert.equal(page.activeElement,origin);
    await deliver(vectors.events.duplicate);assert.equal(page.querySelector('[data-packed-operation="operation-a"]'),null);
    await deliver(vectors.events.retrying);assert.ok(page.querySelector('[data-packed-operation="operation-a"] [data-action="cancel"]'));
    assert.deepEqual(commands,[vectors.commands[0]]);
  } finally {stop();worker.close();dom.window.close();}
});
