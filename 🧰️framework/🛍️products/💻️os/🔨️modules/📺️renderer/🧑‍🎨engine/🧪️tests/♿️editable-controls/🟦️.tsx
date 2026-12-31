/** ♿️ Authored input labels, disability and blur commits survive the retained React interpreter. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { computeAccessibleName, computeAccessibleDescription } from "dom-accessibility-api";
import { afterEach, expect, it } from "vitest";
import Ajv2020 from "ajv";
import fixture from "../🧫️fixtures/♿️editable-controls/🔣️.json";
import idlePresentation from "../🧫️fixtures/♿️editable-controls/idle-presentation.json";
import { createInputLedgerV1, inputActionWindowV1, inputActionWithWindowV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { UiDocumentStore } from "../../🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import ownership from "../🧫️fixtures/🪟️input-window/🔣️.json";
import ownershipSchema from "../../🧬️schema/🪟️input-window/🔣️.json";
import { InterpretedUiNode } from "../../🧱️elements/🗣️Interpreter/🟦️.tsx";
import { UiNodeView } from "../../🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";

import fieldOwnership from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/field-association.json";
import { createTreeWindowContextV1, createTreeWindowSchedulerV1 } from "../../🧱️elements/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { TreeWindowContext } from "../../🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import pageNavigation from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/form-page-window.json";
import formPageViewSchema from "../../../../../../../🔨️modules/🛂️manifest/🪟️view-context/🧬️schema/🔣️.json";
afterEach(cleanup);

it("routes form navigation to the mounted window's local request and never to a document command", () => {
  const law = pageNavigation;
  const refreshes: string[] = [];
  const forwarded: unknown[] = [];
  const scheduler = createTreeWindowSchedulerV1({ refresh: body => { refreshes.push(body); }, setTimer: () => 1, clearTimer: () => {} });
  const context = createTreeWindowContextV1(law.body, scheduler);
  const window = (windowId: string, authoredWindow: string, page: string | number) => {
    const store = new UiDocumentStore(windowId);
    store.loadSnapshot({ surface: windowId, revision: 1, root: 1, layoutEpoch: 0n, nodes: [{
      id: 1, key: windowId + ".next", component: { type: "button", label: windowId, icon: "arrow-right" }, layout: { kind: "leaf", width: "hug", height: "hug" },
      children: [], accessibility: {}, style: {}, bindings: [{ trigger: "activate", action: { scope: law.controller, name: law.action, version: 1 }, args: { windowId: authoredWindow, page } }],
    }] } as any);
    return createElement(TreeWindowContext.Provider, { value: context },
      createElement(InterpretedUiNode, { store, windowId, onAction: () => {}, onIntent: intent => { forwarded.push(intent); } }));
  };
  const [left, right] = law.windows;
  const mounted = render(createElement("div", {}, window(left, left, law.second), window(right, left, law.later)));
  fireEvent.click(mounted.getByRole("button", { name: left }));
  fireEvent.click(mounted.getByRole("button", { name: right }));
  expect(refreshes).toEqual([law.body]);
  expect(scheduler.viewStateFields().treeWindows).toEqual([{ bodyKey: law.body, nodeKey: left, offset: law.second, rows: 1 }]);
  expect(forwarded).toEqual([]);

  scheduler.reportWindows(law.body, [{ nodeKey: "measured-list", offset: 8, rows: 4 }], 20);
  scheduler.setFormPage(law.body, right, law.later);
  for (const invalid of law.invalid) scheduler.setFormPage(law.body, left, invalid as number);
  scheduler.settled(law.body);
  expect(refreshes).toEqual([law.body, law.body]);
  const produced = { locale: "en", terminology: "native", ...scheduler.viewStateFields() };
  expect(new Ajv2020({ strict: false }).compile(formPageViewSchema)(produced)).toBe(true);
  const requests = produced.treeWindows!;
  expect(requests.find(row => row.nodeKey === left)).toMatchObject({ offset: law.second, rows: 1 });
  expect(requests.find(row => row.nodeKey === right)).toMatchObject({ offset: law.later, rows: 1 });
  expect(requests.find(row => row.nodeKey === "measured-list")).toMatchObject({ open: true, offset: 8, rows: 4 });
  scheduler.reset();
  expect(scheduler.viewStateFields()).toEqual({});
});

for (const fixture of fieldOwnership.labelRows) it("associates the published control with its field in " + fixture.locale, () => {
  const { surface, field, control, replacement } = fieldOwnership;
  const store = new UiDocumentStore(surface);
  const layout = { kind: "leaf", width: "hug", height: "hug" };
  const record = (id: number, key: string, component: object, children: number[], accessibility = {}) => ({ id, key, component, layout, children, accessibility, style: {} });
  const publish = (revision: number, key: string, component: object, name?: string) => store.loadSnapshot({ surface, revision, root: 0, layoutEpoch: 0n, nodes: [
    record(0, field, { type: "container", role: "field", label: fixture.label, description: fixture.description, error: fixture.error, required: true }, [1]),
    record(1, key, component, [], name ? { label: name } : {}),
  ] } as any);
  publish(1, control, { type: "input", kind: "number", value: "1" });
  const view = render(createElement(InterpretedUiNode, { store, onAction: () => {}, onIntent: () => {} }));
  const label = () => view.container.querySelector("[data-slot=field-label]")!;
  const number = view.getByRole("spinbutton", { name: fixture.label });
  expect(label().getAttribute("for")).toBe(number.id);
  expect(number.id).toBe(surface + "/" + control);
  expect(computeAccessibleDescription(number)).toBe(fixture.description + " " + fixture.error);
  expect(number.getAttribute("aria-required")).toBe("true");
  expect(number.getAttribute("aria-invalid")).toBe("true");

  act(() => publish(2, replacement, { type: "input", kind: "number", value: "2" }, fixture.explicit));
  const renamed = view.getByRole("spinbutton", { name: fixture.explicit });
  expect(label().getAttribute("for")).toBe(renamed.id);
  expect(renamed.id).toBe(surface + "/" + replacement);

  act(() => publish(3, replacement, { type: "slider", min: 0, max: 10, step: 1, value: 2 }));
  expect(view.getByRole("slider", { name: fixture.label })).toBeDefined();
  expect(label().tagName).toBe("SPAN");
  act(() => publish(4, replacement, { type: "text", text: fixture.description }));
  expect(label().tagName).toBe("SPAN");
  expect(label().hasAttribute("for")).toBe(false);

  act(() => store.loadSnapshot({ surface, revision: 5, root: 0, layoutEpoch: 0n, nodes: [
    record(0, "fields", { type: "container" }, [1, 3]),
    record(1, field, { type: "container", role: "field", label: fixture.label }, [2]),
    record(2, control, { type: "input", kind: "number", value: "1" }, []),
    record(3, fieldOwnership.otherField, { type: "container", role: "field", label: fixture.otherLabel }, [4]),
    { ...record(4, fieldOwnership.otherControl, { type: "input", kind: "number", value: "2" }, []), disabled: true },
  ] } as any));
  const first = view.getByRole("spinbutton", { name: fixture.label }) as HTMLInputElement;
  const second = view.getByRole("spinbutton", { name: fixture.otherLabel }) as HTMLInputElement;
  expect([first.value, second.value]).toEqual(["1", "2"]);
  expect([first.disabled, second.disabled]).toEqual([false, true]);
});


import crossInputs from "../🧫️fixtures/↔️input-commits/🔣️.json";
import { inputCommitLaneV1 } from "../../🧱️elements/🗣️Interpreter/🎯️commit-lane/🟦️.ts";
import { LocalDocumentOwnerRegistryV1 } from "../../🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";

for (const order of ["publication-first", "completion-first"] as const) it(`keeps a keyed rename draft on its storage row with ${order}`, async () => {
  const store = new UiDocumentStore("keyed-rename");
  const owners = new LocalDocumentOwnerRegistryV1();
  const owner = owners.acquire({ pluginId: "stdio", appId: "pdf", sessionInstanceId: 1, runtimeKey: "rename", clientInstanceId: "client" });
  const intents: any[] = [];
  const completions: ((outcome: InputOutcomeV1) => void)[] = [];
  const target = "stdio-input.v1/pdf/renameSnapshotKey/info-extra-row-0";
  const publish = (name: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "keyed-rename", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{
    id: 1, key: "info-extra-0-key", component: { type: "input", kind: "text", value: name, commit: "blur", draftTarget: target, publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Key" }, bindings: [{ trigger: "commit", action: { scope: "pdf", name: "renameSnapshotKey", version: 1 }, args: { path: `/info/extra/${name}` } }],
  }] } as any);
  publish("Custom", "1", 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context: { store, localDocumentOwner: owner, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>(resolve => completions.push(resolve)); } } }));
  const input = view.getByRole("textbox", { name: "Key" }) as HTMLInputElement;
  fireEvent.change(input, { target: { value: "Renamed" } });
  fireEvent.blur(input);
  expect(intents.map(intent => [intent.action.name, intent.args.path, intent.input])).toEqual([["renameSnapshotKey", "/info/extra/Custom", "Renamed"]]);
  await act(async () => {
    const complete = () => completions.shift()!({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: "2" } });
    if (order === "publication-first") { publish("Renamed", "2", 2); complete(); } else { complete(); await Promise.resolve(); publish("Renamed", "2", 2); }
  });
  expect(input.value).toBe("Renamed");
  fireEvent.change(input, { target: { value: "Final" } });
  fireEvent.blur(input);
  expect(intents.map(intent => [intent.args.path, intent.input])).toEqual([["/info/extra/Custom", "Renamed"], ["/info/extra/Renamed", "Final"]]);
  await act(async () => {
    const complete = () => completions.shift()!({ kind: "applied", inputSeq: 2, commit: { operation: "2", revision: "3" } });
    if (order === "publication-first") { publish("Final", "3", 3); complete(); } else { complete(); await Promise.resolve(); publish("Final", "3", 3); }
  });
  expect(input.value).toBe("Final");
  expect(view.queryByRole("alert")).toBeNull();
  owners.retireAll();
});

for (const order of ["publication-first", "completion-first"] as const) it(`serializes sibling windows and awaits their own publication with ${order}`, async () => {
  const law = crossInputs;
  const owners = new LocalDocumentOwnerRegistryV1();
  const owner = owners.acquire({ pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: law.owner, clientInstanceId: "client-one" });
  const surfaces = [{}, {}];
  const published = law.fields.map((field) => ({ target: field.target, value: field.base, revision: law.baseRevision }));
  const listeners = [new Set<() => void>(), new Set<() => void>()];
  const sent: { index: number; revision: string }[] = [];
  const completions: ((outcome: InputOutcomeV1) => void)[] = [];
  const requests = surfaces.map((surface, index) => inputCommitLaneV1(owner).submit({ read: () => published[index]!, expected: law.fields[index]!.draft, active: () => true, subscribe: (listener) => { listeners[index]!.add(listener); return () => { listeners[index]!.delete(listener); }; }, send: () => { sent.push({ index, revision: published[index]!.revision }); return new Promise<InputOutcomeV1>((resolve) => completions.push(resolve)); } }));
  const done = Promise.all(requests);
  expect(sent).toHaveLength(law.expected.pending);
  const first = () => completions.shift()!({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: law.firstRevision } });
  const publishFirst = () => { published[0] = { ...published[0]!, value: law.fields[0]!.draft, revision: law.firstRevision }; for (const listener of listeners[0]!) listener(); };
  if (order === "publication-first") { publishFirst(); first(); } else { first(); await Promise.resolve(); publishFirst(); }
  await new Promise((resolve) => queueMicrotask(() => queueMicrotask(() => resolve(undefined))));
  expect(sent).toHaveLength(law.expected.pending);
  expect(listeners[0]!.size).toBe(0);
  expect(listeners[1]!.size).toBe(1);
  published[1] = { ...published[1]!, revision: law.firstRevision };
  for (const listener of listeners[1]!) listener();
  await new Promise((resolve) => queueMicrotask(() => queueMicrotask(() => resolve(undefined))));
  expect(sent).toEqual([{ index: 0, revision: law.baseRevision }, { index: 1, revision: law.firstRevision }]);
  published[1] = { ...published[1]!, value: law.fields[1]!.draft, revision: law.secondRevision };
  for (const listener of listeners[1]!) listener();
  completions.shift()!({ kind: "applied", inputSeq: 2, commit: { operation: "2", revision: law.secondRevision } });
  expect((await done).every((outcome) => outcome.kind === "applied")).toBe(true);
  expect(listeners.map((group) => group.size)).toEqual([0, 0]);
  owners.retireAll();
});

for (const ending of ["retired", "hidden", "foreign", "changed-target", "retired-after-publication", "hidden-after-publication", "foreign-after-publication"] as const) it(`stops a sibling window awaiting publication when ${ending}`, async () => {
  const law = crossInputs;
  const owners = new LocalDocumentOwnerRegistryV1();
  const identity = { pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: law.owner, clientInstanceId: "client-one" };
  const owner = owners.acquire(identity);
  const listeners = [new Set<() => void>(), new Set<() => void>()];
  const published = law.fields.map((field) => ({ target: field.target, value: field.base, revision: law.baseRevision }));
  let visible = true;
  let sent = 0;
  let first: (outcome: InputOutcomeV1) => void = () => {};
  const results = Promise.allSettled(law.fields.map((field, index) => inputCommitLaneV1(owner).submit({ read: () => published[index]!, expected: field.draft, active: () => visible, subscribe: (listener) => { listeners[index]!.add(listener); return () => { listeners[index]!.delete(listener); }; }, send: () => { sent += 1; return new Promise<InputOutcomeV1>((resolve) => { first = resolve; }); } })));
  published[0] = { ...published[0]!, value: law.fields[0]!.draft, revision: law.firstRevision };
  first({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: law.firstRevision } });
  await new Promise((resolve) => queueMicrotask(() => queueMicrotask(() => resolve(undefined))));
  expect(listeners[1]!.size).toBe(1);
  if (ending.endsWith("-after-publication")) {
    published[1] = { ...published[1]!, revision: law.firstRevision };
    for (const listener of listeners[1]!) listener();
  }
  if (ending.startsWith("retired")) owners.retire(identity);
  else {
    if (ending.startsWith("hidden")) visible = false;
    else if (ending.startsWith("foreign")) published[1] = { ...published[1]!, revision: law.foreignRevision };
    else published[1] = { ...published[1]!, target: "replaced", revision: law.firstRevision };
    for (const listener of listeners[1]!) listener();
  }
  await new Promise((resolve) => queueMicrotask(() => queueMicrotask(() => resolve(undefined))));
  expect(sent).toBe(law.expected.pending);
  expect((await results).map((result) => result.status)).toEqual(["fulfilled", "rejected"]);
  expect(listeners.map((group) => group.size)).toEqual([0, 0]);
  owners.retireAll();
});

it("bounds sibling commits and releases every pending publication subscription on retirement", async () => {
  const law = crossInputs;
  const owners = new LocalDocumentOwnerRegistryV1();
  const identity = { pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: law.owner, clientInstanceId: "client-one" };
  const owner = owners.acquire(identity);
  const surface = {};
  const lane = inputCommitLaneV1(owner);
  expect(inputCommitLaneV1(owner)).toBe(lane);
  let sent = 0;
  const listeners = new Set<() => void>();
  const requests = Array.from({ length: law.expected.maxPending + 1 }, () => lane.submit({ read: () => ({ target: law.fields[0]!.target, value: law.fields[0]!.base, revision: law.baseRevision }), expected: law.fields[0]!.draft, active: () => true, subscribe: (listener) => { listeners.add(listener); return () => { listeners.delete(listener); }; }, send: () => { sent += 1; return new Promise<InputOutcomeV1>(() => {}); } }));
  const finished = Promise.allSettled(requests);
  expect(sent).toBe(law.expected.pending);
  expect(listeners.size).toBe(1);
  owners.retire(identity);
  const results = await finished;
  expect(results.every((result) => result.status === "rejected")).toBe(true);
  expect((results.at(-1) as PromiseRejectedResult).reason.message).toBe("Input commit queue is full");
  expect(listeners.size).toBe(0);
  const next = owners.acquire(identity);
  expect(next).not.toBe(owner);
  expect(inputCommitLaneV1(next)).not.toBe(lane);
  owners.retireAll();
});

for (const mode of ["own", "foreign", "changed-sibling", "refused", "retired", "discarded-sibling"] as const) for (const order of ["publication-first", "completion-first"] as const) it(`serializes different retained input targets with ${order} and ${mode}`, async () => {
  const law = crossInputs;
  const store = new UiDocumentStore("cross-inputs");
  const intents: any[] = [];
  const completions: ((outcome: InputOutcomeV1) => void)[] = [];
  const retirements = new Set<() => void>();
  const owner = { id: law.owner, identity: { pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: law.owner, clientInstanceId: "client-one" }, active: true, subscribeRetirement: (listener: () => void) => { retirements.add(listener); return () => { retirements.delete(listener); }; } };
  const context = { store, localDocumentOwner: owner, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve) => completions.push(resolve)); } };
  const publish = (values: readonly string[], revision: string, ordinal: number) => store.loadSnapshot({ surface: "cross-inputs", revision: ordinal, root: 0, layoutEpoch: 0n, nodes: [
    { id: 0, key: "fields", component: { type: "container", role: "section", label: "Fields", defaultOpen: true }, children: [1, 2], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Fields" } },
    ...law.fields.map((field, index) => ({ id: index + 1, key: field.target, component: { type: "input", kind: "text", value: values[index], commit: "blur", draftTarget: field.target, publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: field.label }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: index, revision } }] })),
  ] } as any);
  publish(law.fields.map((field) => field.base), law.baseRevision, 1);
  const view = render(createElement(UiNodeView, { store, id: 0, context }));
  const controls = law.fields.map((field) => view.getByRole("textbox", { name: field.label }) as HTMLInputElement);
  controls.forEach((control, index) => { fireEvent.change(control, { target: { value: law.fields[index]!.draft } }); fireEvent.blur(control); });
  expect(intents).toHaveLength(law.expected.pending);
  if (mode === "retired") {
    await act(async () => { owner.active = false; for (const retire of retirements) retire(); });
    expect(intents).toHaveLength(law.expected.retired);
    expect(retirements.size).toBe(0);
    await act(async () => completions.shift()!({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: law.firstRevision } }));
    expect(intents).toHaveLength(law.expected.retired);
    return;
  }
  if (mode === "refused") {
    await act(async () => completions.shift()!({ kind: "refused", inputSeq: 1, reason: "mutation-rejected", retryable: false }));
    expect(intents).toHaveLength(law.expected.foreign);
    controls.forEach((control, index) => { expect(control.value).toBe(law.fields[index]!.draft); expect(control.getAttribute("aria-invalid")).toBe("true"); });
    return;
  }
  const revision = mode === "foreign" ? law.foreignRevision : law.firstRevision;
  const publishedSibling = mode === "changed-sibling" ? "changed by the first operation" : law.fields[1]!.base;
  if (mode === "discarded-sibling") {
    fireEvent.keyDown(controls[1]!, { key: "Escape" });
    expect(controls[1]!.value).toBe(law.fields[1]!.base);
  }
  const completeFirst = () => completions.shift()!({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: law.firstRevision } });
  if (order === "publication-first") {
    act(() => publish([law.fields[0]!.draft, publishedSibling], revision, 2));
    expect(intents).toHaveLength(law.expected.pending);
    await act(async () => completeFirst());
  } else {
    await act(async () => completeFirst());
    expect(intents).toHaveLength(law.expected.pending);
    await act(async () => publish([law.fields[0]!.draft, publishedSibling], revision, 2));
  }
  if (mode === "discarded-sibling") {
    expect(intents).toHaveLength(law.expected.cancelled);
    expect(controls[1]!.value).toBe(law.fields[1]!.base);
    expect(controls[1]!.hasAttribute("aria-invalid")).toBe(false);
    expect(retirements.size).toBe(0);
    return;
  }
  if (mode !== "own") {
    expect(intents).toHaveLength(law.expected.foreign);
    expect(controls[1]!.value).toBe(law.fields[1]!.draft);
    expect(controls[1]!.getAttribute("aria-invalid")).toBe("true");
    expect(retirements.size).toBe(0);
    return;
  }
  expect(intents).toHaveLength(law.expected.complete);
  expect(intents[1].args.revision).toBe(law.firstRevision);
  expect(intents[1].args.column).toBe(1);
  expect(intents[1].input).toBe(law.fields[1]!.draft);
  await act(async () => {
    publish(law.fields.map((field) => field.draft), law.secondRevision, 3);
    completions.shift()!({ kind: "applied", inputSeq: 2, commit: { operation: "2", revision: law.secondRevision } });
  });
  controls.forEach((control, index) => { expect(control.value).toBe(law.fields[index]!.draft); expect(control.hasAttribute("aria-invalid")).toBe(false); expect(computeAccessibleName(control)).toBe(law.fields[index]!.label); });
});

for (const kind of ["refused", "superseded"] as const) it(`preserves a draft and stops queued edits when the first input is ${kind}`, async () => {
  const law = fixture.queuedAcknowledgements;
  const store = new UiDocumentStore("refused-draft");
  const intents: unknown[] = [];
  let complete: (value: any) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<any>((resolve) => { complete = resolve; }); } };
  store.loadSnapshot({ surface: "refused-draft", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value: law.base, commit: "blur", draftTarget: law.target }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: law.revisionBefore } }] }] } as any);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: law.first } });
  fireEvent.blur(control);
  fireEvent.change(control, { target: { value: law.second } });
  fireEvent.blur(control);
  await act(async () => complete(kind === "refused" ? { kind, inputSeq: 1, reason: "mutation-rejected", retryable: false } : { kind, inputSeq: 1, by: 2 }));
  expect(intents).toHaveLength(law.commandsAfterRefusal);
  expect(control.value).toBe(law.second);
  expect(control.getAttribute("aria-invalid")).toBe("true");
  expect(computeAccessibleName(control)).toBe("Cell");
  fireEvent.keyDown(control, { key: "Escape" });
  expect(control.value).toBe(law.base);
  expect(control.hasAttribute("aria-invalid")).toBe(false);
});

for (const order of ["publication-first", "settlement-first"] as const) it(`queues explicit commits across changing revision guards with ${order}`, async () => {
  const law = fixture.queuedAcknowledgements;
  const store = new UiDocumentStore("queued-draft");
  const intents: any[] = [];
  const completions: (() => void)[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<void>((resolve) => completions.push(resolve)); } };
  const publish = (value: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "queued-draft", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value, commit: "blur", draftTarget: law.target }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision } }] }] } as any);
  publish(law.base, law.revisionBefore, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: law.first } });
  fireEvent.blur(control);
  fireEvent.change(control, { target: { value: law.second } });
  fireEvent.blur(control);
  expect(intents).toHaveLength(law.commandsWhileFirstPending);
  if (order === "settlement-first") {
    await act(async () => completions.shift()!());
    expect(intents).toHaveLength(law.commandsWhileFirstPending);
    act(() => publish(law.first, law.revisionAfterFirst, 2));
  } else {
    act(() => publish(law.first, law.revisionAfterFirst, 2));
    await act(async () => completions.shift()!());
  }
  expect(control.value).toBe(law.second);
  expect(intents).toHaveLength(law.commandsAfterFirstCompletes);
  expect(intents[1].input).toBe(law.second);
  expect(intents[1].args.revision).toBe(law.revisionAfterFirst);
  act(() => publish(law.second, law.revisionAfterSecond, 3));
  await act(async () => completions.shift()!());
  expect(control.value).toBe(law.second);
  fireEvent.blur(control);
  expect(intents).toHaveLength(law.commandsAfterFirstCompletes);
  expect(computeAccessibleName(control)).toBe("Cell");
});

for (const mode of ["external-guard", "normalized-number"] as const) it(`retains the draft correctly across ${mode}`, async () => {
  const law = fixture.queuedAcknowledgements;
  const numeric = mode === "normalized-number";
  const store = new UiDocumentStore("guarded-draft");
  const intents: any[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } };
  const publish = (value: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "guarded-draft", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: numeric ? "number" : "text", value, commit: "blur", draftTarget: law.target }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision } }] }] } as any);
  publish(numeric ? law.normalizedNumber.base : law.base, law.revisionBefore, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole(numeric ? "spinbutton" : "textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: numeric ? law.normalizedNumber.typed : law.first } });
  if (numeric) {
    fireEvent.blur(control);
    expect(intents[0].input).toBe(Number(law.normalizedNumber.typed));
    await act(async () => publish(law.normalizedNumber.published, law.revisionAfterFirst, 2));
    expect(control.hasAttribute("aria-invalid")).toBe(false);
    fireEvent.blur(control);
    expect(intents).toHaveLength(1);
  } else {
    act(() => publish(law.base, law.revisionAfterFirst, 2));
    expect(control.value).toBe(law.first);
    expect(control.getAttribute("aria-invalid")).toBe("true");
    fireEvent.blur(control);
    expect(intents).toHaveLength(0);
  }
  expect(computeAccessibleName(control)).toBe("Cell");
});

for (const test of fixture.cases) for (const locale of ["en","de"] as const) for (const disabled of [false,true]) for (const gesture of fixture.commitGestures) {
  it(`${test.kind} preserves its ${locale} accessible label and disabled=${disabled} on ${gesture}`, () => {
    const component = test.kind === "select" ? { type: "select", value: test.value, items: [{ value: "normal",label: "Normal" }] } : { type: "input",kind: test.kind,value: test.value,commit: "blur" };
    const record = { id: 1,key: "control",component,disabled,children: [],layout: { kind: "leaf",width: "hug",height: "hug" },style: { variant: "plain",size: "md",density: "standard",tone: "neutral",emphasis: "regular" },accessibility: { label: test.label[locale],description: null,live: "off",shortcut: null,hidden: false },bindings: [{ trigger: test.kind === "select" ? "change" : "commit",action: { scope: "drawing-play",name: "patchLayers",version: 1 } }] };
    const store = new UiDocumentStore("editable-controls");
    store.loadSnapshot({ surface: "editable-controls",revision: 1,root: 1,nodes: [record],layoutEpoch: 0n } as any);
    const intents: any[] = [];
    const i18n = createShellI18nInstance(locale);
    receiptLocales.push(i18n);
    const view = render(createElement(UiI18nProvider, { instance: i18n }, createElement(UiNodeView,{ store,id: 1,context: { store,onAction: () => {},onIntent: (intent: unknown) => { intents.push(intent); } } })));
    const control = view.container.querySelector("input, textarea, [role=combobox]") as HTMLInputElement;
    expect(computeAccessibleName(control)).toBe(test.hexLabel?.[locale] ?? test.label[locale]);
    if (test.hexLabel) expect(view.getByRole("button", { name: test.label[locale] })).toBeTruthy();
    expect(control.disabled).toBe(disabled);
    if (!disabled && test.draft) {
      fireEvent.blur(control);
      expect(intents).toHaveLength(fixture.commitCounts.untouched);
      fireEvent.change(control,{ target: { value: test.draft } });
      expect(intents).toHaveLength(0);
      if (gesture === "enter") fireEvent.keyDown(control, { key: "Enter", ctrlKey: test.kind === "longText" });
      else fireEvent.blur(control);
      expect(intents).toHaveLength(fixture.commitCounts.edited);
      fireEvent.blur(control);
      expect(intents).toHaveLength(fixture.commitCounts.repeatedBlur);
      expect(intents[0].trigger).toBe("commit");
      expect(intents[0].input).toEqual(test.kind === "number" ? Number(test.draft) : test.draft);
    }
  });
}

for (const test of fixture.cases) for (const locale of ["en","de"] as const) if (test.field) it(`${test.kind} names both its ${locale} controls after the surrounding field`, () => {
  const expected = test.field[locale];
  const layout = { kind: "leaf",width: "hug",height: "hug" };
  const store = new UiDocumentStore("field-controls");
  store.loadSnapshot({ surface: "field-controls",revision: 1,root: 0,layoutEpoch: 0n,nodes: [
    { id: 0,key: "field",component: { type: "container",role: "field",label: expected.label },layout,children: [1],accessibility: {},style: {} },
    { id: 1,key: "control",component: { type: "input",kind: test.kind,value: test.value,commit: "blur" },layout,children: [],accessibility: {},style: {} },
  ] } as any);
  const i18n = createShellI18nInstance(locale);
  receiptLocales.push(i18n);
  const view = render(createElement(UiI18nProvider, { instance: i18n }, createElement(InterpretedUiNode, { store,onAction: () => {},onIntent: () => {} })));
  expect(view.getByRole("button", { name: expected.swatch })).toBeTruthy();
  expect(computeAccessibleName(view.container.querySelector("input")!)).toBe(expected.hex);
});

it("discards an uncommitted draft when the command target changes at the same published value", () => {
  const test = fixture.selectionChange;
  const store = new UiDocumentStore("selection-draft");
  const intents: unknown[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } };
  const publish = (layer: string, revision: number) => store.loadSnapshot({ surface: "selection-draft", revision, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "position", component: { type: "input", kind: "number", value: test.value, commit: "blur" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Mask X position", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "raster-play", name: "patchLayers", version: 1 }, args: { field: "maskX", layerIds: [layer] } }] }] } as any);
  publish(test.first, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.container.querySelector("input")!;
  fireEvent.change(control, { target: { value: test.draft } });
  expect(control.value).toBe(test.draft);
  act(() => publish(test.next, 2));
  expect(control.value).toBe(test.value);
  fireEvent.blur(control);
  expect(intents).toHaveLength(0);
});

import receiptLaw from "../../../../../🧪️tests/🧫️fixtures/⌨️input-publication-receipt.json";
import type { InputOutcomeV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";

for (const locale of ["en", "de"] as const) for (const order of ["publication-first", "completion-first"] as const) for (const foreign of [false, true]) it(`binds queued input to its native receipt with ${order}, foreign=${foreign} and locale=${locale}`, async () => {
  const law = receiptLaw;
  const store = new UiDocumentStore("causal-draft");
  const intents: any[] = [];
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve) => { complete = resolve; }); } };
  const publish = (value: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "causal-draft", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value, commit: "blur", draftTarget: law.target, publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision } }] }] } as any);
  publish(law.base.value, law.base.revision, 1);
  const i18n = createShellI18nInstance(locale);
  receiptLocales.push(i18n);
  const view = render(createElement(UiI18nProvider, { instance: i18n }, createElement(UiNodeView, { store, id: 1, context })));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  for (const value of law.queued) { fireEvent.change(control, { target: { value } }); fireEvent.blur(control); }
  const publication = foreign ? law.foreignPublication : law.localPublication;
  const applied = { kind: "applied", inputSeq: 1, commit: law.localCompletion } as const;
  if (order === "completion-first") {
    await act(async () => complete(applied));
    expect(intents).toHaveLength(law.expected.dispatchesBeforeLocalPublication);
    if (!foreign) {
      fireEvent.keyDown(control, { key: "Escape" });
      expect(control.value).toBe(law.base.value);
      fireEvent.change(control, { target: { value: law.queued[1] } });
      fireEvent.blur(control);
      expect(intents).toHaveLength(law.expected.dispatchesBeforeLocalPublication);
    }
    act(() => publish(publication.value, publication.revision, 2));
  } else {
    act(() => publish(publication.value, publication.revision, 2));
    expect(control.hasAttribute("aria-invalid")).toBe(false);
    await act(async () => complete(applied));
  }
  expect(intents).toHaveLength(foreign ? law.expected.dispatchesBeforeLocalPublication : law.expected.dispatchesAfterLocalPublication);
  expect(control.value).toBe(law.queued[1]);
  expect(control.hasAttribute("aria-invalid")).toBe(foreign);
  expect(computeAccessibleName(control)).toBe("Cell");
  if (foreign) {
    fireEvent.blur(control);
    expect(intents).toHaveLength(1);
    const labels = fixture.draftRecovery[locale];
    expect(computeAccessibleDescription(control)).toBe(labels.inputDraftConflict);
    fireEvent.click(view.getByRole("button", { name: labels.inputDraftConflict }));
    expect(view.getByRole("dialog").textContent).toContain(labels.inputDraftConflict);
    fireEvent.click(view.getByRole("button", { name: labels.inputDraftDiscard }));
    expect(control.value).toBe(publication.value);
    expect(control.hasAttribute("aria-invalid")).toBe(false);
  } else expect(intents[1].args.revision).toBe(law.localCompletion.revision);
});

import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react";
const receiptLocales: ReturnType<typeof createShellI18nInstance>[] = [];
afterEach(() => { for (const instance of receiptLocales.splice(0)) disposeShellI18nInstance(instance); });

it("retained input commits carry their own window even when another window has focus", () => {
  expect(new Ajv2020({ strict: true }).compile(ownershipSchema)(ownership)).toBe(true);
  const store = new UiDocumentStore("window-owner");
  store.loadSnapshot({ surface: "window-owner", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value: ownership.value, commit: "blur", draftTarget: "cell:0:0" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: ownership.label, description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: ownership.controller, name: ownership.action, version: 1 }, args: { row: 0, column: 0 } }] }] } as any);
  const commits: { intent: any; windowId?: string }[] = [];
  const view = render(createElement("div", {}, createElement("input", { "aria-label": ownership.focused }), createElement(InterpretedUiNode, { store, windowId: ownership.owner, onAction: () => {}, onIntent: (intent: any, windowId?: string) => { commits.push({ intent, windowId }); } } as any)));
  const input = view.getByRole("textbox", { name: ownership.label }) as HTMLInputElement;
  input.focus();
  fireEvent.change(input, { target: { value: ownership.draft } });
  (view.getByRole("textbox", { name: ownership.focused }) as HTMLInputElement).focus();
  expect(commits).toHaveLength(1);
  expect(commits[0]!.windowId).toBe(ownership.owner);
  expect(commits[0]!.intent.input).toBe(ownership.draft);
});

it("window provenance routes scene and retained commands without rewriting their domain arguments", () => {
  const args = { row: 0, column: 0, windowId: ownership.focused };
  const action = { controllerId: ownership.controller, action: ownership.action, args, provenance: { windowId: ownership.focused, origin: "gesture" as const, causedBy: 7 } };
  const owned = inputActionWithWindowV1(action, ownership.owner);
  expect(inputActionWindowV1(owned, ownership.focused)).toBe(ownership.owner);
  expect(owned.args).toBe(args);
  expect(action.provenance.windowId).toBe(ownership.focused);
  const entry = createInputLedgerV1().issue(owned, { windowId: ownership.focused });
  expect(entry.provenance).toMatchObject({ windowId: ownership.owner, origin: "gesture", causedBy: 7 });
  expect(inputActionWindowV1({ controllerId: ownership.controller, action: ownership.action, args }, ownership.owner)).toBe(ownership.focused);
  expect(inputActionWindowV1({ controllerId: ownership.controller, action: ownership.action }, ownership.focused)).toBe(ownership.focused);
});

for (const owned of [false, true]) for (const ending of ["applied", "refused"] as const) it(`bounds same-control explicit commits and preserves the newest draft with owned=${owned}, ending=${ending}`, async () => {
  const law = fixture.queuedAcknowledgements;
  const store = new UiDocumentStore("bounded-local-draft");
  const registry = new LocalDocumentOwnerRegistryV1();
  const localDocumentOwner = owned ? registry.acquire({ pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: "bounded-local-draft", clientInstanceId: "one" }) : null;
  const intents: any[] = [];
  const completions: ((value: InputOutcomeV1) => void)[] = [];
  const context = { store, localDocumentOwner, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve) => completions.push(resolve)); } };
  const publish = (value: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "bounded-local-draft", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value, commit: "blur", draftTarget: law.target, publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Cell" }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision } }] }] } as any);
  publish(law.base, crossInputs.baseRevision, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  for (let index = 0; index < law.admission.maxPending; index += 1) { fireEvent.change(control, { target: { value: `${law.first}${index}` } }); fireEvent.blur(control); }
  expect(intents).toHaveLength(1);
  expect(control.hasAttribute("aria-invalid")).toBe(false);
  fireEvent.change(control, { target: { value: law.admission.overflowDraft } });
  fireEvent.blur(control);
  expect(control.getAttribute("aria-invalid")).toBe("true");
  expect(control.value).toBe(law.admission.overflowDraft);
  await act(async () => {
    if (ending === "applied") publish(`${law.first}0`, crossInputs.firstRevision, 2);
    completions.shift()!(ending === "applied" ? { kind: "applied", inputSeq: 1, commit: { operation: "1", revision: crossInputs.firstRevision } } : { kind: "refused", inputSeq: 1, reason: "mutation-rejected", retryable: false });
  });
  expect(intents).toHaveLength(1);
  expect(control.value).toBe(law.admission.overflowDraft);
  expect(control.getAttribute("aria-invalid")).toBe("true");
  fireEvent.keyDown(control, { key: "Escape" });
  expect(control.value).toBe(ending === "applied" ? `${law.first}0` : law.base);
  expect(control.hasAttribute("aria-invalid")).toBe(false);
  fireEvent.change(control, { target: { value: law.admission.recoveredDraft } });
  fireEvent.blur(control);
  expect(intents).toHaveLength(2);
  expect(intents[1].input).toBe(law.admission.recoveredDraft);
  await act(async () => registry.retireAll());
});

for (const ending of ["applied", "refused", "rejected"] as const) it(`keeps a retained button busy through ${ending} and prevents duplicate stale dispatch`, async () => {
  const law = fixture.queuedAcknowledgements;
  const store = new UiDocumentStore("button-admission");
  const intents: any[] = [];
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  let reject: (reason: Error) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve, fail) => { complete = resolve; reject = fail; }); } };
  const publish = (revision: string, ordinal: number) => store.loadSnapshot({ surface: "button-admission", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "add-row", component: { type: "button", label: law.button.label, icon: "plus" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: law.button.label }, bindings: [{ trigger: "activate", action: { scope: "csv", name: "add-row", version: 1 }, args: { revision } }] }] } as any);
  publish(crossInputs.baseRevision, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const button = view.getByRole("button", { name: law.button.label }) as HTMLButtonElement;
  button.focus();
  fireEvent.click(button);
  fireEvent.click(button);
  expect(intents).toHaveLength(law.button.pendingDispatches);
  expect(button.disabled).toBe(false);
  expect(button.getAttribute("aria-disabled")).toBe("true");
  expect(button.getAttribute("aria-busy")).toBe("true");
  expect(document.activeElement).toBe(button);
  act(() => publish(crossInputs.firstRevision, 2));
  expect(button.disabled).toBe(false);
  expect(button.getAttribute("aria-disabled")).toBe("true");
  await act(async () => {
    if (ending === "rejected") reject(new Error("transport ended"));
    else complete(ending === "applied" ? { kind: "applied", inputSeq: 1, commit: { operation: "1", revision: crossInputs.firstRevision } } : { kind: "refused", inputSeq: 1, reason: "mutation-rejected", retryable: false });
  });
  expect(button.disabled).toBe(false);
  expect(button.hasAttribute("aria-busy")).toBe(false);
  expect(button.hasAttribute("aria-disabled")).toBe(false);
  expect(document.activeElement).toBe(button);
  fireEvent.click(button);
  expect(intents).toHaveLength(law.button.settledDispatches);
  expect(intents[1].args.revision).toBe(crossInputs.firstRevision);
});

it("a retired button completion cannot release the replacement owner's pending action", async () => {
  const law = fixture.queuedAcknowledgements.button;
  const store = new UiDocumentStore("button-owner");
  store.loadSnapshot({ surface: "button-owner", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "add-row", component: { type: "button", label: law.label, icon: "plus" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: law.label }, bindings: [{ trigger: "activate", action: { scope: "csv", name: "add-row", version: 1 } }] }] } as any);
  const owners = new LocalDocumentOwnerRegistryV1();
  const identity = { pluginId: "stdio", appId: "csv", sessionInstanceId: 1, runtimeKey: "button-owner", clientInstanceId: "one" };
  const first = owners.acquire(identity);
  const completions: (() => void)[] = [];
  const context = { store, localDocumentOwner: first, onAction: () => {}, onIntent: () => new Promise<void>((resolve) => completions.push(resolve)) };
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const button = view.getByRole("button", { name: law.label }) as HTMLButtonElement;
  fireEvent.click(button);
  owners.retire(identity);
  view.rerender(createElement(UiNodeView, { store, id: 1, context: { ...context, localDocumentOwner: owners.acquire(identity) } }));
  expect(button.disabled).toBe(false);
  fireEvent.click(button);
  expect(completions).toHaveLength(law.settledDispatches);
  await act(async () => completions[0]!());
  expect(button.disabled).toBe(false);
  expect(button.getAttribute("aria-disabled")).toBe("true");
  await act(async () => completions[1]!());
  expect(button.disabled).toBe(false);
  expect(button.hasAttribute("aria-disabled")).toBe(false);
  owners.retireAll();
});

for (const disabled of [false, true]) it(`retained buttons read the current publication at activation before React commits, disabled=${disabled}`, () => {
  const law = fixture.queuedAcknowledgements.button;
  const store = new UiDocumentStore("button-fresh-binding");
  const intents: any[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } };
  const publish = (revision: string, ordinal: number, disabled: boolean) => store.loadSnapshot({ surface: "button-fresh-binding", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "add-row", component: { type: "button", label: law.label, icon: "plus" }, disabled, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: law.label }, bindings: [{ trigger: "activate", action: { scope: "csv", name: "add-row", version: 1 }, args: { revision } }] }] } as any);
  publish(crossInputs.baseRevision, 1, false);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const button = view.getByRole("button", { name: law.label });
  act(() => { publish(crossInputs.firstRevision, 2, disabled); fireEvent.click(button); });
  expect(intents).toHaveLength(disabled ? 0 : 1);
  if (!disabled) expect(intents[0].args.revision).toBe(crossInputs.firstRevision);
});

import dispositionLaw from "../🧫️fixtures/🚦️input-draft-disposition/🔣️.json";

for (const law of dispositionLaw.cases) it(law.name, async () => {
  const store = new UiDocumentStore("history-refusal");
  const intents: unknown[] = [];
  let complete: (value: any) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<any>((resolve) => { complete = resolve; }); } };
  store.loadSnapshot({ surface: "history-refusal", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: law.kind, value: law.base, commit: "blur", draftTarget: "cell" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Cell" }, bindings: [{ trigger: "commit", action: { scope: "draw", name: "rename", version: 1 }, args: {} }] }] } as any);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.container.querySelector<HTMLInputElement | HTMLTextAreaElement>("input,textarea")!;
  fireEvent.change(control, { target: { value: law.submitted } });
  fireEvent.blur(control);
  if ("cancelled" in law && law.cancelled) fireEvent.keyDown(control, { key: "Escape" });
  if (law.draft !== law.submitted) fireEvent.change(control, { target: { value: law.draft } });
  await act(async () => complete({ kind: "refused", inputSeq: 1, reason: "dispatch-failed", retryable: false, draftDisposition: law.disposition, diagnostic: { code: "timeTravel.frozen", message: "unparsed diagnostic" } }));
  expect(control.value).toBe(law.expected);
  expect(control.hasAttribute("aria-invalid")).toBe(law.conflicted);
  expect(computeAccessibleName(control)).toBe("Cell");
  expect(intents).toHaveLength(1);
});

import commitLaw from "../🧫️fixtures/♿️editable-controls/🎛️commit-gestures.json";

const roleOfKind = (kind: string) => (kind === "toggle" ? "checkbox" : kind === "number" ? "spinbutton" : "textbox");

function mountCommitNode(surface: string, key: string, component: unknown, label: string, trigger: string, args: unknown, description?: string) {
  const record = { id: 1, key, component, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label, ...(description ? { description } : {}) }, bindings: [{ trigger, action: { scope: commitLaw.scope, name: commitLaw.action, version: 1 }, args }] };
  const store = new UiDocumentStore(surface);
  store.loadSnapshot({ surface, revision: 1, root: 1, layoutEpoch: 0n, nodes: [record] } as any);
  const intents: any[] = [];
  const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } } }));
  return { view, intents };
}

for (const locale of ["en", "de"] as const) for (const gesture of commitLaw.gestures) it(`retains committed scalar control labels and commands in ${locale} on ${gesture}`, () => {
  for (const row of commitLaw.scalars) {
    const label = row.label[locale];
    const component = row.kind === "toggle" ? { type: "toggle", appearance: "checkbox", on: row.value } : { type: "input", kind: row.kind, value: String(row.value), commit: "blur" };
    const { view, intents } = mountCommitNode("commit-scalar", row.id, component, label, row.trigger, row.args);
    const element = view.getByRole(roleOfKind(row.kind), { name: label }) as HTMLInputElement;
    expect(computeAccessibleName(element)).toBe(label);
    element.focus();
    expect(document.activeElement).toBe(element);
    if (row.kind === "toggle") fireEvent.click(element);
    else {
      fireEvent.blur(element);
      expect(intents).toHaveLength(commitLaw.counts.untouched);
      fireEvent.change(element, { target: { value: row.draft } });
      expect(intents).toHaveLength(commitLaw.counts.draft);
      if (gesture === "enter") fireEvent.keyDown(element, { key: "Enter", ctrlKey: row.kind === "longText" });
      else fireEvent.blur(element);
    }
    expect(intents).toHaveLength(commitLaw.counts.committed);
    expect(intents[0].trigger).toBe(row.trigger);
    expect(intents[0].action).toEqual({ scope: commitLaw.scope, name: commitLaw.action, version: 1 });
    expect(intents[0].args).toEqual(row.args);
    expect(intents[0].input).toBe(row.input);
    fireEvent.blur(element);
    expect(intents).toHaveLength(commitLaw.counts.repeated);
    view.unmount();
  }
});

for (const locale of ["en", "de"] as const) it(`retains ordered collection commands in ${locale}`, () => {
  for (const row of commitLaw.collection) {
    const label = row.label[locale];
    const editable = row.operation === "set";
    const kind = (row as { kind?: string }).kind ?? "button";
    const component = !editable ? { type: "button", label, icon: "" } : kind === "toggle" ? { type: "toggle", appearance: "checkbox", on: row.value } : { type: "input", kind, value: String(row.value), commit: "blur" };
    const { view, intents } = mountCommitNode("commit-collection", row.id, component, label, !editable ? "activate" : kind === "toggle" ? "change" : "commit", row.args);
    const element = view.getByRole(!editable ? "button" : roleOfKind(kind), { name: label });
    expect(computeAccessibleName(element)).toBe(label);
    element.focus();
    expect(document.activeElement).toBe(element);
    if (!editable || kind === "toggle") fireEvent.click(element);
    else { fireEvent.change(element, { target: { value: row.draft } }); fireEvent.keyDown(element, { key: "Enter", ctrlKey: kind === "longText" }); }
    expect(intents).toHaveLength(1);
    expect(intents[0].args).toEqual(row.args);
    if (editable) expect(intents[0].input).toBe(row.input);
    view.unmount();
  }
});

for (const locale of ["en", "de"] as const) it(`retains metadata actions and read-only status diagnostics in ${locale}`, () => {
  const law = commitLaw.metadata;
  for (const facet of law.facets) {
    const label = facet.label[locale];
    const select = facet.widget === "select";
    const component = select ? { type: "select", value: facet.value, items: law.formats.map(format => ({ value: format.value, label: format.label[locale] })) } : { type: "input", kind: "text", value: facet.value, commit: "blur" };
    const { view, intents } = mountCommitNode("commit-metadata", facet.id, component, label, select ? "change" : "commit", facet.args);
    const input = view.getByRole(select ? "combobox" : "textbox", { name: label });
    expect(computeAccessibleName(input)).toBe(label);
    if (select) {
      fireEvent.keyDown(input, { key: "ArrowDown", code: "ArrowDown" });
      const optionLabel = law.formats.find(format => format.value === facet.draft)!.label[locale];
      const option = view.getByRole("option", { name: optionLabel });
      expect(computeAccessibleName(option)).toBe(optionLabel);
      fireEvent.click(option);
    } else {
      fireEvent.change(input, { target: { value: facet.draft } });
      fireEvent.blur(input);
    }
    expect(intents).toHaveLength(1);
    expect(intents[0].args).toEqual(facet.args);
    expect(intents[0].action).toEqual({ scope: commitLaw.scope, name: commitLaw.action, version: 1 });
    expect(intents[0].input).toBe(facet.input);
    fireEvent.blur(input);
    expect(intents).toHaveLength(1);
    view.unmount();
  }
  for (const status of law.statuses) {
    const label = status.label[locale], description = status.description[locale];
    const store = new UiDocumentStore("commit-status");
    store.loadSnapshot({ surface: "commit-status", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: status.state, component: { type: "text", value: label }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label, description, live: law.live }, bindings: [] }] } as any);
    const intents: unknown[] = [];
    const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } } }));
    const output = view.container.querySelector(`[data-ui-node-key="${status.state}"]`)!;
    expect(computeAccessibleName(output)).toBe(label);
    expect(output.getAttribute("aria-label")).toBe(label);
    expect(computeAccessibleDescription(output)).toBe(description);
    expect(output.getAttribute("aria-live")).toBe(law.live);
    expect(output.textContent).toContain(label);
    fireEvent.click(output);
    fireEvent.keyDown(output, { key: "Enter" });
    expect(intents).toHaveLength(law.readOnlyActionCount);
    view.unmount();
  }
});

import femFieldIntents from "../🧫️fixtures/🧱️field-intent/🔣️.json";

for (const locale of ["en", "de"] as const) for (const law of femFieldIntents.cases) it(`emits only authored FEM detail field ${law.scope}.${law.field} in ${locale}`, async () => {
  const args = { field: law.field, id: law.id };
  const store = new UiDocumentStore("fem-field-intent");
  const publish = (revision: number) => store.loadSnapshot({ surface: "fem-field-intent", revision, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "field", component: { type: "input", kind: law.kind, value: law.before, step: law.kind === "number" ? 0.1 : undefined }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: law.label[locale] }, bindings: [{ trigger: "change", action: { scope: law.scope, name: law.action, version: 1 }, args }] }] } as any);
  publish(1);
  const intents: any[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } };
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole(law.kind === "number" ? "spinbutton" : "textbox", { name: law.label[locale] }) as HTMLInputElement;
  expect(computeAccessibleName(control)).toBe(law.label[locale]);
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(control, law.after);
  control.dispatchEvent(new Event("input", { bubbles: true }));
  await act(async () => { publish(2); await Promise.resolve(); });
  fireEvent.blur(control);
  await act(async () => { await Promise.resolve(); await Promise.resolve(); });
  expect(intents.length).toBeGreaterThan(0);
  const expected = law.kind === "number" ? Number(law.after) : law.after;
  for (const intent of intents) {
    expect(intent.args).toEqual(args);
    const input = intent.input && typeof intent.input === "object" ? intent.input.value : intent.input;
    expect(input).toBe(expected);
    for (const sibling of Object.keys(law.siblings)) {
      expect(Object.hasOwn(intent.args, sibling)).toBe(false);
      if (intent.input && typeof intent.input === "object") expect(Object.hasOwn(intent.input, sibling)).toBe(false);
    }
  }
});
for (const [typed, canonical] of [["TRUE", "true"], ["007", "7"], ["", ""]] as const) for (const mode of ["stable-node", "moved-node"] as const) it(`reconciles the draft ${JSON.stringify(typed)} to the model's canonical ${JSON.stringify(canonical)} once its commit is acknowledged with ${mode}`, async () => {
  const store = new UiDocumentStore("canonical-draft");
  const intents: any[] = [];
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve) => { complete = resolve; }); } };
  const publish = (value: string, revision: string, ordinal: number, id: number) => store.loadSnapshot({ surface: "canonical-draft", revision: ordinal, root: id, layoutEpoch: 0n, nodes: [{ id, key: "cell", component: { type: "input", kind: "text", value, commit: "blur", draftTarget: "cell:canonical", publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: "0" } }] }] } as any);
  const base = typed === "" ? "temporary" : "";
  publish(base, "10", 1, 1);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: typed } });
  fireEvent.blur(control);
  expect(intents).toHaveLength(1);
  if (mode === "moved-node") {
    act(() => publish(base, "10", 2, 2));
    view.rerender(createElement(UiNodeView, { store, id: 2, context }));
  }
  const id = mode === "moved-node" ? 2 : 1;
  const current = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  act(() => publish(canonical, "11", 3, id));
  await act(async () => complete({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: "11" } }));
  expect(current.value).toBe(canonical);
  expect(current.hasAttribute("data-draft-dirty")).toBe(false);
});

it("settles a no-op commit that publishes nothing without leaving the draft dirty", async () => {
  const store = new UiDocumentStore("noop-draft");
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: () => new Promise<InputOutcomeV1>((resolve) => { complete = resolve; }) };
  store.loadSnapshot({ surface: "noop-draft", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value: "", commit: "blur", draftTarget: "cell:noop", publicationRevision: "10" }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: "0" } }] }] } as any);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: "x" } });
  fireEvent.blur(control);
  await act(async () => complete({ kind: "applied", inputSeq: 1 }));
  expect(control.value).toBe("");
  expect(control.hasAttribute("data-draft-dirty")).toBe(false);
});

for (const phase of ["typed", "committed"] as const) it(`keeps a ${phase} draft and its commit when the host replaces the input element`, async () => {
  const store = new UiDocumentStore("replaced-draft");
  const intents: any[] = [];
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>((resolve) => { complete = resolve; }); } };
  const publish = (value: string, revision: string, ordinal: number) => store.loadSnapshot({ surface: "replaced-draft", revision: ordinal, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value, commit: "blur", draftTarget: "cell:replaced", publicationRevision: revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: "0" } }] }] } as any);
  publish("", "10", 1);
  const first = render(createElement(UiNodeView, { store, id: 1, context }));
  const typed = first.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(typed, { target: { value: "kept" } });
  if (phase === "committed") fireEvent.blur(typed);
  first.unmount();
  const second = render(createElement(UiNodeView, { store, id: 1, context }));
  const replaced = second.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  expect(replaced.value).toBe("kept");
  if (phase === "typed") {
    expect(replaced.hasAttribute("data-draft-dirty")).toBe(true);
    fireEvent.blur(replaced);
  }
  expect(intents).toHaveLength(1);
  expect(intents[0].input).toBe("kept");
  act(() => publish("kept", "11", 2));
  await act(async () => complete({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: "11" } }));
  expect(replaced.value).toBe("kept");
  expect(replaced.hasAttribute("data-draft-dirty")).toBe(false);
});

import sharedDraft from "../🧫️fixtures/♿️editable-controls/👯️shared-draft.json";

it("keeps showing the typed draft in the window that stays after another window of the same draft target closes", () => {
  const store = new UiDocumentStore("shared-draft");
  const intents: any[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>(() => {}); } };
  const node = (id: number) => ({ id, key: `cell-${id}`, component: { type: "input", kind: "text", value: sharedDraft.published, commit: "blur", draftTarget: sharedDraft.draftTarget, publicationRevision: sharedDraft.revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: `Cell ${id}`, description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: "0" } }] });
  store.loadSnapshot({ surface: "shared-draft", revision: 1, root: 1, layoutEpoch: 0n, nodes: [node(1), node(2)] } as any);
  const first = render(createElement(UiNodeView, { store, id: 1, context }));
  const second = render(createElement(UiNodeView, { store, id: 2, context }));
  second.unmount();
  const control = first.getByRole("textbox", { name: "Cell 1" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: sharedDraft.typed } });
  expect(control.value).toBe(sharedDraft.expected.shownAfterTyping);
  expect(control.hasAttribute("data-draft-dirty")).toBe(sharedDraft.expected.dirtyAfterTyping);
  fireEvent.blur(control);
  expect(intents.map((intent) => ({ input: intent.input }))).toEqual(sharedDraft.expected.commits);
});

it("keeps the typed draft when a node replaces another node of the same draft target", () => {
  const store = new UiDocumentStore("replacing-draft");
  const intents: any[] = [];
  const context = { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); return new Promise<InputOutcomeV1>(() => {}); } };
  const node = (id: number) => ({ id, key: `cell-${id}`, component: { type: "input", kind: "text", value: sharedDraft.published, commit: "blur", draftTarget: sharedDraft.draftTarget, publicationRevision: sharedDraft.revision }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "csv", name: "set-cell", version: 1 }, args: { row: 0, column: 0, revision: "0" } }] });
  store.loadSnapshot({ surface: "replacing-draft", revision: 1, root: 1, layoutEpoch: 0n, nodes: [node(1), node(2)] } as any);
  const view = render(createElement(UiNodeView, { key: "first", store, id: 1, context }));
  view.rerender(createElement(UiNodeView, { key: "second", store, id: 2, context }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  fireEvent.change(control, { target: { value: sharedDraft.replacement.typed } });
  expect(control.value).toBe(sharedDraft.replacement.expected.shownAfterTyping);
  fireEvent.blur(control);
  expect(intents.map((intent) => ({ input: intent.input }))).toEqual(sharedDraft.replacement.expected.commits);
});


it("starts empty when a draft target returns whose applied commit was published under another target", async () => {
  const law = sharedDraft.returning;
  const store = new UiDocumentStore("returning-draft");
  let complete: (outcome: InputOutcomeV1) => void = () => {};
  const context = { store, onAction: () => {}, onIntent: () => new Promise<InputOutcomeV1>((resolve) => { complete = resolve; }) };
  const publish = (step: number) => store.loadSnapshot({ surface: "returning-draft", revision: step + 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value: law.published, commit: "blur", draftTarget: law.targets[step], publicationRevision: String(step + 10) }, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, accessibility: { label: "Cell", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: { scope: "map", name: "add", version: 1 }, args: { step } }] }] } as any);
  publish(0);
  const view = render(createElement(UiNodeView, { store, id: 1, context }));
  const shown = () => (view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement).value;
  const seen = [shown()];
  fireEvent.change(view.getByRole("textbox", { name: "Cell" }), { target: { value: law.typed } });
  fireEvent.blur(view.getByRole("textbox", { name: "Cell" }));
  act(() => publish(1));
  await act(async () => complete({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: "11" } }));
  seen.push(shown());
  act(() => publish(2));
  seen.push(shown());
  expect(seen).toEqual(law.expected.shown);
});

it("shows idle presentation while preserving canonical edits", () => {
  const law = idlePresentation;
  expect(new Intl.NumberFormat("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(Number(law.value))).toBe(law.presentation);
  const store = new UiDocumentStore("idle-presentation");
  const intents: any[] = [];
  store.loadSnapshot({ surface: "idle-presentation", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", kind: "text", value: law.value, presentation: law.presentation, commit: "blur" }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: law.label }, bindings: [{ trigger: "commit", action: { scope: "sheet", name: "set-cell", version: 1 }, args: {} }] }] } as any);
  const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } } }));
  const control = view.getByRole("textbox", { name: law.label }) as HTMLInputElement;
  expect(computeAccessibleName(control)).toBe(law.label);
  expect(control.value).toBe(law.presentation);
  fireEvent.focus(control); expect(control.value).toBe(law.value);
  fireEvent.blur(control); expect(control.value).toBe(law.presentation); expect(intents).toHaveLength(0);
  fireEvent.focus(control); fireEvent.change(control, { target: { value: law.edited } }); fireEvent.blur(control);
  expect(intents).toHaveLength(1); expect(intents[0].input).toBe(law.edited); expect(control.value).toBe(law.edited);
});


it("preserves an explicitly empty idle presentation", () => {
  const store = new UiDocumentStore("empty-presentation");
  const intents: unknown[] = [];
  store.loadSnapshot({ surface: "empty-presentation", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{ id: 1, key: "cell", component: { type: "input", value: idlePresentation.emptyValue, presentation: idlePresentation.emptyPresentation, placeholder: "placeholder", commit: "blur" }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Cell" }, bindings: [{ trigger: "commit", action: { scope: "sheet", name: "set-cell", version: 1 }, args: {} }] }] } as any);
  const view = render(createElement(UiNodeView, { store, id: 1, context: { store, onAction: () => {}, onIntent: (intent: unknown) => { intents.push(intent); } } }));
  const control = view.getByRole("textbox", { name: "Cell" }) as HTMLInputElement;
  expect(control.value).toBe(idlePresentation.emptyPresentation); expect(control.hasAttribute("placeholder")).toBe(false); fireEvent.focus(control); expect(control.value).toBe(idlePresentation.emptyValue); fireEvent.blur(control); expect(control.value).toBe(idlePresentation.emptyPresentation); expect(intents).toHaveLength(0);
});

for (const [provider, label] of [["xlsx-formula-en", "Function suggestions"], ["xlsx-formula-de", "Funktionsvorschläge"]]) it("offers accessible spreadsheet completions in " + provider, () => {
  const store = new UiDocumentStore("formula");
  const intents: unknown[] = [];
  store.loadSnapshot({ surface: "formula", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{
    id: 1, key: "cell", component: { type: "input", kind: "text", value: "", commit: "blur", completion: provider }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "A1" }, bindings: [{ trigger: "commit", action: { scope: "xlsx", name: "set-cell", version: 1 }, args: {} }],
  }] } as any);
  const view = render(createElement(InterpretedUiNode, { store, onAction: () => {}, onIntent: intent => { intents.push(intent); } }));
  const input = view.getByRole("combobox", { name: "A1" }) as HTMLInputElement;
  fireEvent.focus(input);
  fireEvent.change(input, { target: { value: "=SU", selectionStart: 3, selectionEnd: 3 } });
  expect(view.getByRole("listbox", { name: label })).toBeDefined();
  expect(view.getByRole("option", { name: "SUBSTITUTE" }).getAttribute("aria-selected")).toBe("true");
  expect(view.getByRole("option", { name: "SUBSTITUTE" }).id).toBe(input.getAttribute("aria-activedescendant"));
  fireEvent.keyDown(input, { key: "ArrowDown" });
  expect(view.getByRole("option", { name: "SUBTOTAL" }).getAttribute("aria-selected")).toBe("true");
  expect(view.getByRole("option", { name: "SUBTOTAL" }).id).toBe(input.getAttribute("aria-activedescendant"));
  fireEvent.keyDown(input, { key: "ArrowDown" });
  expect(view.getByRole("option", { name: "SUM" }).getAttribute("aria-selected")).toBe("true");
  expect(view.getByRole("option", { name: "SUM" }).id).toBe(input.getAttribute("aria-activedescendant"));
  fireEvent.keyDown(input, { key: "Enter" });
  expect(input.value).toBe("=SUM(");
  expect(view.getByRole("status", { name: provider === "xlsx-formula-de" ? "Funktionsargumente" : "Function arguments" }).textContent).toContain(provider === "xlsx-formula-de" ? "Zahl1" : "number1");
  fireEvent.change(input, { target: { value: "=AV", selectionStart: 3, selectionEnd: 3 } });
  fireEvent.mouseDown(view.getByRole("option", { name: "AVERAGE" }));
  expect(input.value).toBe("=AVERAGE(");
  fireEvent.change(input, { target: { value: "=_xlfn._xlws.FIL", selectionStart: 16, selectionEnd: 16 } });
  fireEvent.mouseDown(view.getByRole("option", { name: "FILTER" }));
  expect(input.value).toBe("=_xlfn._xlws.FILTER(");
  expect(view.getByRole("status", { name: provider === "xlsx-formula-de" ? "Funktionsargumente" : "Function arguments" }).textContent).toContain(provider === "xlsx-formula-de" ? "Matrix" : "array");
  fireEvent.change(input, { target: { value: "=SU", selectionStart: 3, selectionEnd: 3 } });
  fireEvent.keyDown(input, { key: "Escape" });
  expect(view.queryByRole("listbox")).toBeNull();
  expect(input.value).toBe("=SU");
  expect(intents).toEqual([]);
});

it("queries formula preview only for a changed draft", async () => {
  const store = new UiDocumentStore("preview-guard");
  const queries: string[] = [];
  store.loadSnapshot({ surface: "preview-guard", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{
    id: 1, key: "cell", component: { type: "input", kind: "text", value: "=SUM(1,2)", commit: "blur", completion: "xlsx-formula-en", publicationRevision: "1" }, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "A1" }, bindings: [{ trigger: "commit", action: { scope: "xlsx", name: "set-cell", version: 1 }, args: {} }],
  }] } as any);
  const view = render(createElement(InterpretedUiNode, { store, onAction: () => {}, onIntent: () => {}, queryDraft: async (_record: unknown, value: string) => { queries.push(value); return "4"; } } as any));
  const input = view.getByRole("combobox", { name: "A1" });
  await act(async () => { fireEvent.focus(input); await Promise.resolve(); });
  expect(queries).toEqual([]);
  await act(async () => { fireEvent.change(input, { target: { value: "=SUM(1,3)", selectionStart: 9, selectionEnd: 9 } }); await Promise.resolve(); });
  expect(queries).toEqual(["=SUM(1,3)"]);
  expect(view.getByText("Preview: 4")).toBeDefined();
});
