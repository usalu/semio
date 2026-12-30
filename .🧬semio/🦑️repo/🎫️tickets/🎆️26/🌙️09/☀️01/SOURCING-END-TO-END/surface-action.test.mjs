import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { surfaceActionArgs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/surface-action.ts";

const fixture = JSON.parse(await readFile(new URL("./surface-action-fixture.json", import.meta.url), "utf8"));
for (const { note, surface, window, args, expected } of fixture) {
  test(note, () => {
    const input = args && Object.freeze(args);
    assert.deepEqual(surfaceActionArgs(surface, input, window), expected);
    if (!window && !Object.hasOwn(args ?? {}, "windowId")) {
      assert.equal(Object.hasOwn(surfaceActionArgs(surface, input), "windowId"), false);
    }
  });
}
