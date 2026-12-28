import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { documentActivityForRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts";
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
test("one shell shares its activity and separate shells remain isolated", () => {
  const root = {}, other = {}, first = documentActivityForRootV1(root), second = documentActivityForRootV1(other);
  expect(documentActivityForRootV1(root)).toBe(first); expect(second).not.toBe(first);
  const switcher = first.documentSwitchesV1.begin("opening");
  expect(first.documentSwitchesV1.current()).toBe(switcher); expect(second.documentSwitchesV1.current()).toBeNull();
  switcher.end(); expect(first.documentSwitchesV1.current()).toBeNull();
  expect(first.currentSignsV1()).not.toBe(second.currentSignsV1());
});
test("document consumers use their shell owner rather than retired module globals", () => {
  const read = (path: string) => readFileSync(base + path, "utf8");
  const core = read("🏛️ShellHost/🧩️shell-core-state/🟦️.ts"), shell = read("🏛️ShellHost/🟦️.tsx"), canvas = read("📐️Canvas2dHost/🔶️scene/🟦️.tsx"), effects = read("🏛️ShellHost/⚡️host-effects/🟦️.ts"), writers = read("📚️DocumentLibrary/🗄️browser-documents/🟦️.ts");
  expect(core).toContain("documentsForShellV1(scope.rootRef)");
  expect(shell).toContain("documentsForShellV1(shellScope.rootRef)");
  expect(canvas).toContain("documentActivityForRootV1(shellScope?.rootRef ?? cameraRef)");
  expect(effects).toContain("core.documents.documentSwitchesV1.choiceMark()");
  expect(writers).not.toContain("browserDocumentTabV1");
});
