import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import policy from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🛡️access-policy/🔣️.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🛡️access-policy/🧬️schema/🔣️.json" with { type: "json" };
import { DOCUMENT_ACCESS_PORT_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🪝️host-ports/📄️document-access/🟦️.ts";

test("the extracted port agrees with independent SQL policy evaluation for every directory role", () => {
  const validate = new Ajv({ strict: false }).compile({ ...schema.$defs.DirectoryAccessPolicyV1, $defs: schema.$defs });
  expect(validate(policy)).toBe(true);
  const db = new Database(":memory:");
  try {
    const query = db.query(`select case when exists(select 1 from json_each(?1, '$.grants') g, json_each(g.value, '$.roles') r, json_each(g.value, '$.actions') a where json_extract(g.value, '$.effect') = 'deny' and json_type(g.value, '$.spaceKinds') is null and r.value = ?2 and a.value = 'document.write') then 0 when exists(select 1 from json_each(?1, '$.grants') g, json_each(g.value, '$.roles') r, json_each(g.value, '$.actions') a where json_extract(g.value, '$.effect') = 'allow' and json_type(g.value, '$.spaceKinds') is null and r.value = ?2 and a.value = 'document.write') then 1 else 0 end as allowed`);
    for (const role of schema.$defs.DirectoryAccessRoleV1.enum) {
      const expected = (query.get(JSON.stringify(policy), role) as { allowed: number }).allowed === 1;
      expect(DOCUMENT_ACCESS_PORT_V1.permitsDocumentWrite(role as Parameters<typeof DOCUMENT_ACCESS_PORT_V1.permitsDocumentWrite>[0])).toBe(expected);
    }
  } finally { db.close(); }
});
