/** 🛬️ The map file drop fixture through the shell's port. */
import { expect, test } from "bun:test";
import { fileDropPortV1 } from "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import drop from "../🧫️fixtures/🛬️file-drop.json";

const dropApp = {
  commands: drop.ports.map((port) => ({ id: port.command, args: [{ id: "fileDrop", schema: { options: port.accept.map((value) => ({ value })) } }, { id: "fileDropBytes", schema: { max: port.maximumBytes } }, { id: "fileDropText", schema: {} }] })),
} as unknown as Parameters<typeof fileDropPortV1>[0];

test("each dropped file goes to the command that imports its format", () => {
  for (const file of drop.files) {
    const port = drop.ports.find((entry) => entry.command === file.command);
    expect(fileDropPortV1(dropApp, { name: file.name, type: "" })).toEqual(port && { action: port.command, accept: port.accept, maximumBytes: port.maximumBytes, readAs: "text" });
  }
});
