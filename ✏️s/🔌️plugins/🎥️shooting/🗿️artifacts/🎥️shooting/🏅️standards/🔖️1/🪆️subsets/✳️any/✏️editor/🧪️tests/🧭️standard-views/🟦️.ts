/** 🔭️ Checks the shared standard view vectors against three's independent `lookAt` basis. */
import { expect, test } from "bun:test";
import { PerspectiveCamera, Vector3 } from "three";
import { appShortcutRowsV1, shortcutConflictsV1, type ShortcutRowV1 } from "../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import shell from "../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🔣️shell.json";
import fixture from "../🧫️fixtures/🧫️standard-views/🔣️.json";

const keyed = [...fixture.views, fixture.perspective];

test("every standard view key is a control of its own and meets no other key", () => {
  const rows = appShortcutRowsV1(
    {
      keybindings: [...fixture.otherKeys.map((keys) => ({ keys, action: { action: "other " + keys } })), ...keyed.map((sample) => ({ keys: sample.keys, action: { action: "setStandardView", args: { view: sample.view } } }))],
      actions: [{ id: "setStandardView", kind: "view", label: fixture.actionLabel, args: [{ id: "view", schema: { options: keyed.map((sample) => ({ value: sample.view, label: sample.label })) } }] }],
    },
    (label, locale) => (label as { en: string; de: string })[locale],
  );
  const views = rows.filter((row) => row.controlId.startsWith("setStandardView"));
  expect(views.map((row) => [row.controlId, row.keys, row.label.en, row.label.de, row.topic])).toEqual(
    keyed.map((sample) => ["setStandardView:view=" + sample.view, sample.keys, fixture.actionLabel.en + ": " + sample.label.en, fixture.actionLabel.de + ": " + sample.label.de, "view"]),
  );
  const shellRows = shell.map((row): ShortcutRowV1 => ({ ...row, label: { en: row.controlId, de: row.controlId }, topic: "application", scope: "shell", contexts: [] }));
  for (const apple of [false, true]) expect(shortcutConflictsV1([...shellRows, ...rows], apple)).toEqual([]);
});

for (const sample of fixture.views) {
  test("standard view " + sample.view + " has a defined screen basis", () => {
    const camera = new PerspectiveCamera();
    camera.up.fromArray(sample.up);
    camera.position.fromArray(sample.direction).multiplyScalar(10);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld(true);
    const right = new Vector3().setFromMatrixColumn(camera.matrixWorld, 0);
    const up = new Vector3().setFromMatrixColumn(camera.matrixWorld, 1);
    right.toArray().forEach((value, axis) => expect(value).toBeCloseTo(sample.screenRight[axis]!, 9));
    expect(new Vector3(...fixture.worldUp).dot(up)).toBeGreaterThanOrEqual(-1e-9);
    expect(new Vector3(...sample.direction).length()).toBeCloseTo(1, 9);
    expect(Math.abs(new Vector3(...sample.direction).dot(new Vector3(...sample.up)))).toBeLessThan(0.99);
  });
}
