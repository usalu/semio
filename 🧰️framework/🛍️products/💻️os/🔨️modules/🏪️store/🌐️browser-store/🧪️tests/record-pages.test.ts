import { expect, test } from "bun:test";
import { requireBrowserRecordPageV1 } from "../🧾️record-page/🟦️.ts";
import fixture from "./record-pages.json";

for (const row of fixture.pages) test(row.name, () => {
  const page = () => requireBrowserRecordPageV1(row.prefix, row.after ?? undefined, row.limit);
  if ("error" in row) expect(page).toThrow(row.error);
  else expect(page).not.toThrow();
});
