import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { transformFolderWriteTrialV1 } from "./bim-folder-write-trial.mjs";

test("patches one frozen folder writer with the actual live acknowledgment change", async () => {
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
  const response = await fetch(`http://127.0.0.1:6307/@fs/Users/ueli/.l/3f08/s/bim-example/${path}`);
  expect(response.status).toBe(200);
  const served = await response.text();
  const live = await readFile(path, "utf8");
  expect(transformFolderWriteTrialV1(served, live)).toContain("await response.text();\n  state.folderArchive = bytes;");
  expect(() => transformFolderWriteTrialV1(served + served, live)).toThrow();
  expect(() => transformFolderWriteTrialV1(served, "")).toThrow();
});
