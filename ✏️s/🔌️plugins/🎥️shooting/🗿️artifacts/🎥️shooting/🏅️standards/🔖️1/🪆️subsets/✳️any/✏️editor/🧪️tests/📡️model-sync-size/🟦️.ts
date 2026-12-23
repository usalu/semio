/** 📡️ Checks which model files still sync against Node's own base64 encoder. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧫️model-sync-size/🔣️.json";

const urlBytes = (fileBytes: number) => (fileBytes === 0 ? 0 : fixture.urlPrefix.length + Buffer.alloc(fileBytes).toString("base64").length);

for (const sample of fixture.cases) {
  test("model sync size: " + sample.case, () => {
    expect(urlBytes(sample.previousFileBytes) + urlBytes(sample.fileBytes) <= fixture.operationBytes).toBe(sample.syncs);
  });
}
