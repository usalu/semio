// @vitest-environment node
import { describe, expect, it } from "vitest";
import { carriesOsFilesV1, FILE_DROP_TARGET_ATTRIBUTE, installNaturalFileDropV1 } from "../../🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🟦️.ts";

type Transfer = { types: string[]; files: File[]; dropEffect?: string };
const fire = (target: EventTarget, type: "dragover" | "drop", dataTransfer: Transfer | null): Event => {
  const event = new Event(type, { cancelable: true });
  Object.assign(event, { dataTransfer });
  target.dispatchEvent(event);
  return event;
};
const files = (...names: string[]): File[] => names.map((name) => new File(["x"], name));

describe("OS file drop onto the shell", () => {
  it("marks only the window under the files and clears the mark on leave, drop, foreign drags and uninstall", () => {
    const target = new EventTarget();
    const uninstall = installNaturalFileDropV1(target, async () => undefined);
    const element = (windowed: boolean) => {
      const attributes = new Set<string>();
      const self = { attributes, setAttribute: (name: string) => { attributes.add(name); }, removeAttribute: (name: string) => { attributes.delete(name); } };
      return { ...self, closest: (selector: string) => (selector === (windowed ? '[data-slot="window"]' : "canvas") ? self : null) };
    };
    const send = (type: string, under: unknown, extra: Record<string, unknown> = {}): void => {
      const event = new Event(type, { cancelable: true });
      Object.assign(event, { dataTransfer: { types: ["Files"], files: [] }, ...extra });
      Object.defineProperty(event, "target", { value: under });
      target.dispatchEvent(event);
    };
    const [map, canvas] = [element(true), element(false)];
    const marks = (): boolean[] => [map, canvas].map(({ attributes }) => attributes.has(FILE_DROP_TARGET_ATTRIBUTE));
    send("dragover", map);
    expect(marks()).toEqual([true, false]);
    send("dragleave", map, { relatedTarget: canvas });
    expect(marks()).toEqual([true, false]);
    send("dragover", canvas);
    expect(marks()).toEqual([false, true]);
    send("dragleave", canvas, { relatedTarget: null });
    expect(marks()).toEqual([false, false]);
    send("dragover", map);
    send("drop", map);
    expect(marks()).toEqual([false, false]);
    send("dragover", map);
    send("dragover", map, { dataTransfer: { types: ["text/plain"] } });
    expect(marks()).toEqual([false, false]);
    send("dragover", map);
    uninstall();
    expect(marks()).toEqual([false, false]);
  });

  it("accepts a drag that carries files and announces a copy", () => {
    const target = new EventTarget();
    installNaturalFileDropV1(target, async () => undefined);
    const transfer: Transfer = { types: ["Files"], files: [] };
    expect(fire(target, "dragover", transfer).defaultPrevented).toBe(true);
    expect(transfer.dropEffect).toBe("copy");
  });

  it("leaves text, links and semio payload drags to their own handlers", () => {
    const target = new EventTarget();
    const opened: string[] = [];
    installNaturalFileDropV1(target, async (file) => { opened.push(file.name); });
    for (const types of [["text/plain"], ["text/uri-list"], ["application/x-semio-node"], []]) {
      expect(fire(target, "dragover", { types, files: files("a.xlsx") }).defaultPrevented).toBe(false);
      expect(fire(target, "drop", { types, files: files("a.xlsx") }).defaultPrevented).toBe(false);
    }
    expect(fire(target, "drop", null).defaultPrevented).toBe(false);
    expect(opened).toEqual([]);
  });

  it("opens every dropped file in order, one after the other", async () => {
    const target = new EventTarget();
    const log: string[] = [];
    let release: () => void = () => undefined;
    installNaturalFileDropV1(target, async (file) => {
      log.push(`start:${file.name}`);
      await new Promise<void>((resolve) => { release = resolve; });
      log.push(`end:${file.name}`);
    });
    expect(fire(target, "drop", { types: ["Files"], files: files("a.xlsx", "b.xlsx") }).defaultPrevented).toBe(true);
    await Promise.resolve();
    expect(log).toEqual(["start:a.xlsx"]);
    release();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(log).toEqual(["start:a.xlsx", "end:a.xlsx", "start:b.xlsx"]);
    release();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(log.at(-1)).toBe("end:b.xlsx");
  });

  it("ignores events another handler already took", () => {
    const target = new EventTarget();
    const opened: string[] = [];
    target.addEventListener("drop", (event) => event.preventDefault());
    installNaturalFileDropV1(target, async (file) => { opened.push(file.name); });
    fire(target, "drop", { types: ["Files"], files: files("taken.xlsx") });
    expect(opened).toEqual([]);
  });

  it("stops accepting drops after uninstall", () => {
    const target = new EventTarget();
    const opened: string[] = [];
    const uninstall = installNaturalFileDropV1(target, async (file) => { opened.push(file.name); });
    uninstall();
    expect(fire(target, "drop", { types: ["Files"], files: files("late.xlsx") }).defaultPrevented).toBe(false);
    expect(opened).toEqual([]);
  });

  it("leaves files a placement takes to the open document and opens the rest", async () => {
    const target = new EventTarget();
    const opened: string[] = [];
    const placed: string[] = [];
    installNaturalFileDropV1(target, async (file) => { opened.push(file.name); }, (dropped) => dropped.every((file) => file.name.endsWith(".svg")) ? Promise.resolve(void placed.push(...dropped.map((file) => file.name))) : undefined);
    fire(target, "drop", { types: ["Files"], files: files("a.svg", "b.svg") });
    fire(target, "drop", { types: ["Files"], files: files("c.xlsx") });
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect([placed, opened]).toEqual([["a.svg", "b.svg"], ["c.xlsx"]]);
  });

  it("tells a placement what the files were dropped on and where", () => {
    const target = new EventTarget();
    const placed: unknown[] = [];
    installNaturalFileDropV1(target, async () => undefined, (dropped, on, client) => Promise.resolve(void placed.push([dropped.length, on === target, client])));
    const event = new Event("drop", { cancelable: true });
    Object.assign(event, { dataTransfer: { types: ["Files"], files: files("a.glb") }, clientX: 12, clientY: 34 });
    target.dispatchEvent(event);
    expect(placed).toEqual([[1, true, { x: 12, y: 34 }]]);
  });

  it("recognises OS files only by the Files type", () => {
    expect(carriesOsFilesV1({ types: ["Files"] })).toBe(true);
    expect(carriesOsFilesV1({ types: ["text/plain", "Files"] })).toBe(true);
    expect(carriesOsFilesV1({ types: ["text/plain"] })).toBe(false);
    expect(carriesOsFilesV1(null)).toBe(false);
    expect(carriesOsFilesV1(undefined)).toBe(false);
  });
});
