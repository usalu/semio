import { expect, test } from "bun:test";
import { parsePart21, readPart21Header } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts";
import vector from "./ifc-edition-header.json";

test("edition selection reads the actual header without consuming instance data", () => {
  for (const schema of vector.schemas) {
    const text = `ISO-10303-21;
HEADER;
/* FILE_SCHEMA(('UNKNOWN')); */
FILE_DESCRIPTION(('${vector.description.replaceAll("'", "''")}'),'2;1');
FILE_NAME('input.ifc','2026-12-27T00:00:00',('author'),('org'),'app','system','');
FILE_SCHEMA(('${schema}'));
ENDSEC;
`;
    const probe = readPart21Header(text + vector.corruptData);
    expect(probe.fileSchema).toEqual([{ kind: "aggregate", value: [{ kind: "string", value: schema }] }]);
    expect(parsePart21(text + "DATA; ENDSEC; END-ISO-10303-21;").header).toEqual(probe);
    expect(() => parsePart21(text + vector.corruptData)).toThrow();
  }
});
