import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
it("passes the close-dialog signal to the supersede archive task", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", "utf8");
  expect(source).toContain('saveFile: async (signal) => (await exportDocumentArchive({ ...owned, signal })) === "saved"');
});
