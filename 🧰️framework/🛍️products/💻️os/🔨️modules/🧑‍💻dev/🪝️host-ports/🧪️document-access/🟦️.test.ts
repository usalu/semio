import { expect, test } from "bun:test";
import { DOCUMENT_ACCESS_PORT_V1 } from "../📄️document-access/🟦️.ts";
import cases from "../../../📇️directory/🛡️access-policy/🧪️tests/🧫️fixtures/🔣️.json";

test("document access agrees with the declared policy fixtures", () => {
  for (const role of ["author", "spectator"] as const) {
    const row = cases.vectors.find((item: { name: string }) => item.name === `${role} document.write in a studio`);
    expect(row).toBeDefined();
    expect(DOCUMENT_ACCESS_PORT_V1.permitsDocumentWrite(role)).toBe(row!.permitted);
  }
  expect(DOCUMENT_ACCESS_PORT_V1.permitsDocumentWrite("unknown" as never)).toBe(false);
  expect(DOCUMENT_ACCESS_PORT_V1.permitsDocumentWrite("agent-editor" as never)).toBe(false);
});
