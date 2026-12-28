import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { browserDocumentAttachmentV1 } from "../🟦️.ts";
import cases from "./attachments.json";

test("the browser document status follows the folder that holds the workbook", () => {
  using oracle = new Database(":memory:");
  const firstBrowser = oracle.query<{ id: string; path: string }, [string]>(`
    SELECT entry.value ->> 0 AS id, binding.value ->> 'path' AS path
    FROM json_each(?1) AS entry, json_each(entry.value, '$[1].persistenceBindings') AS binding
    WHERE binding.value ->> 'kind' = 'folder'
      AND (binding.value ->> 'path' = '/@browser' OR substr(binding.value ->> 'path', 1, 10) = '/@browser/')
    GROUP BY 1 + 0 HAVING count(*) = 1
  `);
  for (const row of cases) {
    const attachments = row.attachments.map(([key, entry]) => [String(key), entry as { persistenceBindings: { kind: string; path?: string }[] }] as const);
    const result = browserDocumentAttachmentV1(attachments);
    const expected = firstBrowser.get(JSON.stringify(row.attachments));
    expect<string>(result.kind, row.name).toBe(row.kind);
    expect(result.kind === "folder" ? [result.key, result.path] : null, row.name).toEqual(row.expected);
    expect(expected === null ? null : [expected.id, expected.path], row.name).toEqual(row.expected);
  }
});
