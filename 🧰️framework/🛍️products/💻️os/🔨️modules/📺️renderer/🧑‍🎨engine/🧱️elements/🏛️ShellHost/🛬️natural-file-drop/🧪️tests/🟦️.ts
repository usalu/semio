import { expect, it } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { droppedWindowV1, FILE_DROP_TARGET_ATTRIBUTE, installNaturalFileDropV1 } from "../🟦️.ts";
import { FILE_DROP_BYTES_ARG, FILE_DROP_TYPES_ARG, importDroppedFilesV1 } from "../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";

it.each(fixture.windows)("$name", ({ target, active, window, under }) => {
  document.body.innerHTML = fixture.page;
  const found = droppedWindowV1(document, document.getElementById(target), active);
  expect([found?.element.id, found?.under]).toEqual([window, under]);
});

it("has no window to offer a page without one", () => {
  document.body.innerHTML = "<header></header>";
  expect(droppedWindowV1(document, document.body, "active")).toBeNull();
});

it("marks the window or standalone canvas under an OS file drag", () => {
  document.body.innerHTML = fixture.page;
  const uninstall = installNaturalFileDropV1(document, async () => {});
  const Event = document.defaultView!.Event;
  try {
    for (const { type, target, types, marked } of fixture.highlights) {
      const event = new Event(type, { bubbles: true, cancelable: true });
      Object.defineProperty(event, "dataTransfer", { value: { types, files: [] } });
      document.getElementById(target)!.dispatchEvent(event);
      const highlighted = document.querySelectorAll(`[${FILE_DROP_TARGET_ATTRIBUTE}]`);
      expect(Array.from(highlighted, (element) => element.id)).toEqual(marked === null ? [] : [marked]);
    }
  } finally {
    uninstall();
  }
});

it.each(fixture.files)("hands $name to the window's app only when it takes the format", async ({ name, imported }) => {
  const app = { controllerId: "controller", commands: [{ id: "import", args: [{ id: FILE_DROP_TYPES_ARG, schema: { options: fixture.takes.map((value) => ({ value })) } }, { id: FILE_DROP_BYTES_ARG, schema: { max: 1024 } }] }], modes: [] } as unknown as AppDefinition;
  const opened: string[] = [];
  const dispatched: string[] = [];
  const taken = importDroppedFilesV1(app, "active", [new File([""], name)], { open: async (file) => void opened.push(file.name), dispatch: async (action) => void dispatched.push(action.action), refuse: () => {}, report: () => {} });
  await taken;
  expect([taken !== undefined, dispatched]).toEqual([imported, imported ? ["import"] : []]);
  expect(opened).toEqual([]);
});
