import * as React from "react";
import { createRoot } from "react-dom/client";
import { expect, test, vi } from "vitest";
import { beginOperationTaskV1, cancelScopedOperationTaskV1, operationTasksSnapshotV1 } from "../../🧵️tasks/🟦️.ts";
import { DocumentExportBands, OperationDocumentLoadBand, OperationImportBand, type DocumentExportBandSource } from "../🟦️.tsx";
import { documentTransferTasksV1, type TaskManagerDocumentTransferV1 } from "../../../../🧵️TaskManager/🟦️.tsx";
import { createOperationDocumentLoadsV1 } from "../../🟦️.ts";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { trackFileIntakeV1 } from "../intake.ts";
import fixture from "./intake.json";
import exportFixture from "./export.json";

for (const moveAway of [false, true]) test(`intake cancellation preserves keyboard focus (move away: ${moveAway})`, async () => {
  const shell = document.createElement("div"); shell.dataset.shellId = "one";
  const before = document.createElement("button"); before.textContent = "Before"; shell.append(before);
  const mount = document.createElement("div"); shell.append(mount);
  const after = document.createElement("button"); after.textContent = "After"; shell.append(after); document.body.append(shell);
  const root = createRoot(mount), owner = {}, abort = new AbortController();
  let cancellations = 0;
  let release!: () => void; const held = new Promise<void>(resolve => { release = resolve; });
  let work!: Promise<void>;
  try {
    await React.act(async () => { root.render(<OperationImportBand locale="en" owner={owner} />); });
    before.focus();
    await React.act(async () => { work = trackFileIntakeV1(owner, { title: fixture.name, signal: abort.signal, cancel: () => { cancellations++; abort.abort(); } }, async report => { report(fixture.completed, fixture.total); await held; }); });
    const button = shell.querySelector<HTMLButtonElement>("[data-semio-file-intake-band] button")!;
    button.focus(); expect(document.activeElement).toBe(button);
    await React.act(async () => { button.click(); });
    expect(abort.signal.aborted).toBe(true); expect(button.getAttribute("aria-disabled")).toBe("true"); expect(document.activeElement).toBe(button);
    await React.act(async () => { button.click(); }); expect(cancellations).toBe(1);
    if (moveAway) after.focus();
    await React.act(async () => { release(); await work; });
    expect(document.activeElement).toBe(moveAway ? after : before);
  } finally { release(); await React.act(async () => { root.unmount(); }); shell.remove(); }
});

test("intake retirement never restores focus into a different shell", async () => {
  const other = document.createElement("div"); other.dataset.shellId = "other"; const prior = document.createElement("button"); other.append(prior); document.body.append(other);
  const shell = document.createElement("div"); shell.dataset.shellId = "one"; document.body.append(shell);
  const root = createRoot(shell), owner = {}, abort = new AbortController(); let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; }); let work!: Promise<void>;
  try {
    await React.act(async () => { root.render(<OperationImportBand locale="en" owner={owner} />); });
    prior.focus();
    await React.act(async () => { work = trackFileIntakeV1(owner, { title: fixture.name, signal: abort.signal, cancel: () => abort.abort() }, async () => { await held; }); });
    shell.querySelector<HTMLButtonElement>("[data-semio-file-intake-band] button")!.focus();
    await React.act(async () => { release(); await work; });
    expect(document.activeElement).not.toBe(prior);
  } finally { release(); await React.act(async () => { root.unmount(); }); shell.remove(); other.remove(); }
});

for (const moveAway of [false, true]) test(`guest import cancellation retains and returns focus (move away: ${moveAway})`, async () => {
  vi.useFakeTimers();
  const shell = document.createElement("div"); shell.dataset.shellId = "one";
  const before = document.createElement("button"); before.textContent = "Before"; shell.append(before);
  const mount = document.createElement("div"); shell.append(mount);
  const after = document.createElement("button"); after.textContent = "After"; shell.append(after); document.body.append(shell);
  const root = createRoot(mount), owner = {}; let cancels = 0;
  let task!: ReturnType<typeof beginOperationTaskV1>;
  try {
    await React.act(async () => { root.render(<OperationImportBand locale="en" owner={owner} />); });
    before.focus();
    await React.act(async () => { task = beginOperationTaskV1({ scope: owner, title: fixture.name, actionId: "importModel", owner: "fixture", current: () => true, revealMs: 1, cancel: async () => { cancels++; return { kind: "applied" }; } }); await vi.advanceTimersByTimeAsync(1); });
    const button = shell.querySelector<HTMLButtonElement>("[data-semio-import-band] button")!;
    button.focus(); expect(document.activeElement).toBe(button);
    await React.act(async () => { button.click(); });
    expect(cancels).toBe(1); expect(button.getAttribute("aria-disabled")).toBe("true"); expect(document.activeElement).toBe(button);
    await React.act(async () => { button.click(); }); expect(cancels).toBe(1);
    if (moveAway) after.focus();
    await React.act(async () => { task.end(); });
    expect(document.activeElement).toBe(moveAway ? after : before);
  } finally { task?.end(); await React.act(async () => { root.unmount(); }); shell.remove(); vi.useRealTimers(); }
});

test("guest import controls are isolated by their shell while Tasks remains aggregate", async () => {
  vi.useFakeTimers();
  const shellA = document.createElement("div"), shellB = document.createElement("div"); shellA.dataset.shellId = "a"; shellB.dataset.shellId = "b"; document.body.append(shellA, shellB);
  const rootA = createRoot(shellA), rootB = createRoot(shellB), ownerA = {}, ownerB = {}; let cancels = 0;
  let task!: ReturnType<typeof beginOperationTaskV1>;
  try {
    await React.act(async () => { rootA.render(<OperationImportBand locale="en" owner={ownerA} />); rootB.render(<OperationImportBand locale="en" owner={ownerB} />); });
    await React.act(async () => { task = beginOperationTaskV1({ scope: ownerA, title: fixture.name, actionId: "importModel", owner: "fixture", current: () => true, revealMs: 1, cancel: async () => { cancels++; return { kind: "applied" }; } }); await vi.advanceTimersByTimeAsync(1); });
    expect(shellA.querySelectorAll("[data-semio-import-band]")).toHaveLength(1);
    expect(shellB.querySelectorAll("[data-semio-import-band]")).toHaveLength(0);
    expect(operationTasksSnapshotV1().some(row => row.id === task.id)).toBe(true);
    expect(cancelScopedOperationTaskV1(ownerB, task.id)).toBe(false); expect(cancels).toBe(0);
    await React.act(async () => { shellA.querySelector<HTMLButtonElement>("[data-semio-import-band] button")!.click(); });
    expect(cancels).toBe(1);
    await React.act(async () => { task.end(); });
    expect(operationTasksSnapshotV1().some(row => row.id === task.id)).toBe(false);
  } finally { task?.end(); await React.act(async () => { rootA.unmount(); rootB.unmount(); }); shellA.remove(); shellB.remove(); vi.useRealTimers(); }
});

for (const end of fixture.documentLoadEnds) test(`document load keeps same-shell focus through ${end}`, async () => {
  const shell = document.createElement("div"); shell.dataset.shellId = "one";
  const before = document.createElement("button"); before.textContent = "Before"; shell.append(before);
  const mount = document.createElement("div"); shell.append(mount);
  const after = document.createElement("button"); after.textContent = "After"; shell.append(after); document.body.append(shell);
  const foreignShell = document.createElement("div"); foreignShell.dataset.shellId = "other"; const foreign = document.createElement("button"); foreignShell.append(foreign); document.body.append(foreignShell);
  const scope = createShellScope({ shellId: "one", storage: window.localStorage as never, initialLocale: "en" });
  scope.rootRef.current = shell;
  const root = createRoot(mount), loads = createOperationDocumentLoadsV1();
  const cancel = vi.spyOn(loads, "cancel");
  const token = { instanceId: 1, operation: 9n, generation: 3n };
  let owner!: NonNullable<ReturnType<typeof loads.begin>>;
  try {
    await React.act(async () => { root.render(<ShellScopeProvider scope={scope}><OperationDocumentLoadBand loads={loads} locale="en" /></ShellScopeProvider>); });
    (end === "foreign" ? foreign : before).focus();
    await React.act(async () => { owner = loads.begin("fixture", token, () => true)!; });
    const button = shell.querySelector<HTMLButtonElement>("[data-operation-handoff] button")!;
    button.focus(); expect(document.activeElement).toBe(button);
    if (end === "cancel") {
      await React.act(async () => { button.click(); });
      expect(owner.signal.aborted).toBe(true);
      expect(button.getAttribute("aria-disabled")).toBe("true");
      expect(document.activeElement).toBe(button);
      await React.act(async () => { button.click(); });
      expect(loads.snapshot()[0]?.cancelling).toBe(true);
      expect(cancel).toHaveBeenCalledTimes(1);
    }
    if (end === "move-away") after.focus();
    if (end === "handoff") {
      const actor = document.createElement("div"); actor.dataset.surfacePluginId = "fixture"; actor.dataset.surfaceSessionInstanceId = "1";
      const guest = document.createElement("button"); guest.id = "framework.operation.0000000000000009.cancel"; actor.append(guest);
      await React.act(async () => { shell.append(actor); await Promise.resolve(); });
      expect(shell.querySelector("[data-operation-handoff] button")).toBeNull();
    } else await React.act(async () => { owner.finish(end === "finish"); });
    if (end === "foreign") expect(document.activeElement).not.toBe(foreign);
    else expect(document.activeElement).toBe(end === "move-away" ? after : before);
  } finally { owner?.finish(false); await React.act(async () => { root.unmount(); }); shell.remove(); foreignShell.remove(); }
});

for (const locale of ["en", "de"] as const) test(`intake preparation and encoding update the same accessible row (${locale})`, async () => {
  const shell = document.createElement("div");
  shell.dataset.shellId = "file";
  document.body.append(shell);
  const root = createRoot(shell);
  const owner = {}, signal = new AbortController();
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  let work!: Promise<void>;
  let encode!: () => void;
  try {
    await React.act(async () => { root.render(<OperationImportBand locale={locale} owner={owner} />); });
    await React.act(async () => {
      work = trackFileIntakeV1(owner, { title: fixture.name, signal: signal.signal, cancel: () => signal.abort() }, async (read, prepare) => {
        read(fixture.total, fixture.total);
        prepare({ phase: "preparing" });
        encode = () => prepare({ phase: "encoding", completed: fixture.encoding.yieldBytes, total: fixture.encoding.bytes });
        await held;
      });
    });
    const row = shell.querySelector("[data-semio-file-intake-band]")!;
    const bar = row.querySelector("progress")!;
    const cancel = row.querySelector("button")!;
    expect(row.textContent).toContain(fixture.encoding.labels[locale].preparing);
    expect(bar.hasAttribute("value")).toBe(false);
    cancel.focus();
    await React.act(async () => { encode(); });
    expect(shell.querySelector("[data-semio-file-intake-band]")).toBe(row);
    expect(row.textContent).toContain(fixture.encoding.labels[locale].encoding);
    expect(bar.value).toBe(fixture.encoding.yieldBytes);
    expect(bar.max).toBe(fixture.encoding.bytes);
    expect(document.activeElement).toBe(cancel);
    await React.act(async () => { cancel.click(); release(); await work; });
    expect(signal.signal.aborted).toBe(true);
    expect(shell.querySelector("[data-semio-file-intake-band]")).toBeNull();
  } finally {
    release();
    await React.act(async () => { root.unmount(); });
    shell.remove();
  }
});

for (const law of exportFixture.locales) test("export status keeps exact progress, shell ownership and focus in " + law.locale, async () => {
  function mountedShell(id: string) {
    const shell = document.createElement("section");
    shell.dataset.shellId = id;
    const before = document.createElement("button");
    const mount = document.createElement("div");
    shell.append(before, mount);
    document.body.append(shell);
    return { shell, before, root: createRoot(mount) };
  }

  function projection() {
    const listeners = new Set<() => void>();
    const cancelled: string[] = [];
    let records: readonly TaskManagerDocumentTransferV1[] = [];
    let tasks = documentTransferTasksV1(records);
    const publish = (next: readonly TaskManagerDocumentTransferV1[]) => {
      records = next;
      tasks = documentTransferTasksV1(records);
      listeners.forEach((listen) => listen());
    };
    const source: DocumentExportBandSource = {
      subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
      snapshot: () => tasks,
      cancel(task) {
        cancelled.push(task.id);
        publish(records.map((row) => task.id === "documentTransfer:" + row.id ? { ...row, cancelling: true } : row));
      },
    };
    return { source, publish, cancelled };
  }

  const first = mountedShell("export-owner");
  const second = mountedShell("other-owner");
  const main = projection();
  const other = projection();
  const row: TaskManagerDocumentTransferV1 = {
    id: "original-export", file: exportFixture.name, pluginId: "stdio.gltf", startedAtMs: 1,
    progress: { completed: exportFixture.initial, total: exportFixture.total, text: "64 KiB" },
    cancelling: false, lane: "documentExport",
  };
  try {
    await React.act(async () => {
      first.root.render(<DocumentExportBands source={main.source} locale={law.locale} />);
      second.root.render(<DocumentExportBands source={other.source} locale={law.locale} />);
    });
    first.before.focus();
    await React.act(async () => { main.publish([row, { ...row, id: "file-import", lane: "documentTransfer" }]); });
    const bands = first.shell.querySelectorAll("[data-semio-document-export-band]");
    expect(bands).toHaveLength(1);
    expect(second.shell.querySelector("[data-semio-document-export-band]")).toBeNull();
    const [band] = bands;
    expect(band?.getAttribute("role")).toBe("status");
    expect(band?.textContent).toContain(law.active);
    const progress = band?.querySelector("progress");
    expect(progress?.value).toBe(exportFixture.initial);
    expect(progress?.max).toBe(exportFixture.total);
    await React.act(async () => { main.publish([{ ...row, progress: { completed: exportFixture.updated, total: exportFixture.total, text: "128 KiB" } }]); });
    expect(band?.querySelector("progress")).toBe(progress);
    expect(progress?.value).toBe(exportFixture.updated);
    const button = band?.querySelector<HTMLButtonElement>("button")!;
    expect(button.textContent).toContain(law.cancel);
    button.focus();
    await React.act(async () => { button.click(); });
    expect(band?.textContent).toContain(law.cancelling);
    expect(button.getAttribute("aria-disabled")).toBe("true");
    await React.act(async () => { button.click(); });
    expect(main.cancelled).toEqual(["documentTransfer:original-export"]);
    expect(other.cancelled).toEqual([]);
    await React.act(async () => { main.publish([]); });
    expect(first.shell.querySelector("[data-semio-document-export-band]")).toBeNull();
    expect(document.activeElement).toBe(first.before);
  } finally {
    await React.act(async () => { first.root.unmount(); second.root.unmount(); });
    first.shell.remove();
    second.shell.remove();
  }
});

test("folder discovery reports its count and cancels through the visible intake band", async () => {
  const shell = document.createElement("div");
  document.body.append(shell);
  const root = createRoot(shell), owner = {}, abort = new AbortController();
  let work: Promise<unknown> | undefined;
  try {
    await React.act(async () => { root.render(<OperationImportBand locale="en" owner={owner} />); });
    await React.act(async () => {
      work = trackFileIntakeV1(owner, { title: fixture.discovery.name, signal: abort.signal, cancel: () => abort.abort(), phase: "discovering" }, async report => {
        report(fixture.discovery.count, null);
        await new Promise<void>(resolve => abort.signal.addEventListener("abort", () => resolve(), { once: true }));
      });
    });
    const row = shell.querySelector("[data-semio-file-intake-band]")!;
    expect(row.textContent).toContain(fixture.discovery.status);
    expect(row.querySelector("progress")?.hasAttribute("value")).toBe(false);
    await React.act(async () => { row.querySelector<HTMLButtonElement>("button")!.click(); await work; });
    expect(abort.signal.aborted).toBe(true);
    expect(shell.querySelector("[data-semio-file-intake-band]")).toBeNull();
  } finally { abort.abort(); await work; await React.act(async () => { root.unmount(); }); shell.remove(); }
});
