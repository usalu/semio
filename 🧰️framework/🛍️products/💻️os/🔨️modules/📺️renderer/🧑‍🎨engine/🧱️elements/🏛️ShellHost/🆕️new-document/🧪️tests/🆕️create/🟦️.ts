/** 🆕️ New is offered for editors, sits in the File menu under a chord the browser leaves free, and never leaks a half-made document. */
import { MENU_BAR_LAYOUT_V1 } from "../../../../../../../../../../🔨️modules/🛂️manifest/🍔️menu-bar/🟦️.ts";
import Ajv2020 from "ajv/dist/2020";
import { isIconName } from "@semio-tech/assets";
import { expect, it } from "vitest";
import { createNewDocumentV1, emptyDocumentArchiveV1, NEW_DOCUMENT_COMMAND_V1, newDocumentViewStateV1, offersNewDocumentV1 } from "../../🟦️.ts";
import { buildOsCommands } from "../../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import schema from "../../🧬️schema/🔣️.json";

it("declares a File entry in both languages that collides with no shell chord", () => {
  expect(new Ajv2020().compile(schema)(NEW_DOCUMENT_COMMAND_V1)).toBe(true);
  expect(MENU_BAR_LAYOUT_V1.find((menu) => menu.id === "file")!.categories[0]).toBe(NEW_DOCUMENT_COMMAND_V1.category);
  expect(["mod+n", "mod+shift+n", "mod+alt+n", "alt+shift+n"]).not.toContain(NEW_DOCUMENT_COMMAND_V1.chord);
});

it("is one palette command of the File menu in both languages, only where it is offered", () => {
  const command = (locale: "en" | "de", offered: boolean) => buildOsCommands([], [], false, undefined, [], [], false, "native", locale, false, {}, offered).filter((entry) => entry.id === NEW_DOCUMENT_COMMAND_V1.commandId);
  expect(command("en", false)).toEqual([]);
  for (const locale of ["en", "de"] as const) expect(command(locale, true)).toMatchObject([{ label: NEW_DOCUMENT_COMMAND_V1.label[locale], category: NEW_DOCUMENT_COMMAND_V1.category, inPalette: true, keybindings: [{ chord: NEW_DOCUMENT_COMMAND_V1.chord }] }]);
  const others = buildOsCommands([], [], false, undefined, [], [], false, "native", "en", false, {}, true).filter((entry) => entry.id !== NEW_DOCUMENT_COMMAND_V1.commandId);
  expect(others.flatMap((entry) => (entry.keybindings ?? []).map((binding) => binding.chord))).not.toContain(NEW_DOCUMENT_COMMAND_V1.chord);
});

it("offers only renderable icons for visible shell palette commands", () => {
  const commands = buildOsCommands([], [], true, undefined, [], [], true, "native", "en", true, {}, true);
  expect(commands.filter((command) => command.inPalette && command.iconId && !isIconName(command.iconId)).map((command) => command.id)).toEqual([]);
});

it("is offered for editors whose documents can be kept, and for nothing else", () => {
  const io = { artifactSchema: "fixture" };
  expect([offersNewDocumentV1({ role: "editor", io }), offersNewDocumentV1({ role: "viewer", io }), offersNewDocumentV1({ role: "editor" }), offersNewDocumentV1(null)]).toEqual([true, false, false, false]);
});

it("gives the program that is not shown yet the shell's language, terminology and a window of every kind", () => {
  expect(newDocumentViewStateV1({ activeModeId: "draw" }, [{ id: "plan" }, { id: "world" }], "de", "native")).toEqual({
    activeModeId: "draw", locale: "de", terminology: "native",
    windowInstances: [{ id: "plan", windowKindId: "plan" }, { id: "world", windowKindId: "world" }],
    windowId: "plan", activeWindowKindId: "plan",
  });
});

it("reads the empty document out of the program's answer", () => {
  const bytes = (wire: never) => Uint8Array.from(wire as unknown as number[]);
  expect(emptyDocumentArchiveV1([{ notify: {} }, { loadDocument: { pack: [1], spr: [2] } }], bytes)).toEqual({ parent_pack: [1], parent_spr: [2], members: [] });
  expect([emptyDocumentArchiveV1([], bytes), emptyDocumentArchiveV1(undefined, bytes)]).toEqual([null, null]);
});

const port = (fail: "empty" | "keep" | "refuse" | null, abort = new AbortController()) => {
  const calls: string[] = [];
  return {
    calls,
    port: {
      signal: abort.signal,
      previousIdentity: "previous",
      identity: async () => "fresh",
      create: async () => { calls.push("create"); return 7; },
      empty: async () => { calls.push("empty"); if (fail === "empty") throw new Error("empty"); },
      keep: async () => { calls.push("keep"); if (fail === "keep") throw new Error("keep"); return fail !== "refuse"; },
      destroy: async (id: number) => { calls.push(`destroy ${id}`); },
    },
  };
};

it("empties before it keeps, and keeps the shown instance", async () => {
  const made = port(null);
  expect(await createNewDocumentV1(made.port)).toBe(true);
  expect(made.calls).toEqual(["create", "empty", "keep"]);
});

it("retires the instance when emptying or keeping fails or is refused", async () => {
  for (const fail of ["empty", "keep"] as const) {
    const made = port(fail);
    await expect(createNewDocumentV1(made.port)).rejects.toThrow(fail);
    expect(made.calls.at(-1)).toBe("destroy 7");
  }
  const refused = port("refuse");
  expect(await createNewDocumentV1(refused.port)).toBe(false);
  expect(refused.calls.at(-1)).toBe("destroy 7");
});

it("creates nothing once cancelled", async () => {
  const abort = new AbortController();
  abort.abort();
  const made = port(null, abort);
  await expect(createNewDocumentV1(made.port)).rejects.toThrow();
  expect(made.calls).toEqual([]);
});

it("never keeps a candidate whose final identity is missing or matches the open document", async () => {
  for (const identity of ["previous", null]) {
    const made = port(null);
    await expect(createNewDocumentV1({ ...made.port, identity: async () => identity })).rejects.toThrow("new-document.identity-invalid");
    expect(made.calls).toEqual(["create", "empty", "destroy 7"]);
  }
});

