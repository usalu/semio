import {expect,test} from "bun:test";
import Ajv from "ajv";
import inspectionCases from "./🏷️inspection-text.json";
import {readProcessSteps} from "./🟦️.ts";

test("first-party Process witnesses expose the complete journey owners",async()=>{
 const edit=await import("./process-two-peer-edit.ts"),cross=await import("./process-two-peer-cross-undo.ts"),journeys=await import("./process-two-peer-journeys.ts"),law=await import("./process-two-peer-law.ts");
 expect(typeof edit.createEditWitness).toBe("function");expect(typeof cross.createEditWitness).toBe("function");expect(typeof journeys.createReconnectWitness).toBe("function");expect(typeof journeys.createEditWitness).toBe("function");expect(typeof law.splitBaselineV1).toBe("function");
});

test("the Process witness corroborates each selected row with its two localized inspector fields", async () => {
  const identity = { type: "string", pattern: "^step-[a-z0-9-]+$" };
  const schema = {
    type: "array",
    items: {
      type: "object",
      required: ["locale", "rowId", "fields", "expect"],
      properties: {
        locale: { enum: ["en", "de"] },
        rowId: identity,
        fields: { type: "array", items: { type: "string" } },
        expect: {
          anyOf: [
            { type: "null" },
            { type: "object", required: ["id", "kind"], properties: { id: identity, kind: { enum: ["Cut", "Drill", "Attach"] } } },
          ],
        },
      },
    },
  };
  expect(new Ajv().validate(schema, inspectionCases)).toBe(true);
  const signal = new AbortController().signal;
  for (const locale of ["en", "de"] as const) {
    const read = (rows: readonly typeof inspectionCases[number][]) => {
      let selected: typeof inspectionCases[number] | undefined;
      const visible = (text: string, attributes: Record<string, string> = {}) => ({ visible: true, text, attributes });
      const length = String(rows.length);
      return readProcessSteps({
        async click(selector) {
          const key = /\[id="panel:artifact\/(step-[a-z0-9-]+)"\]$/u.exec(selector)?.[1];
          if (key !== undefined) selected = rows.find(row => row.rowId === key);
        },
        async observe(selector) {
          if (selector.endsWith(" [data-tree-window-key]")) return [visible("", {
            "data-tree-window-total": length,
            "data-tree-window-offset": "0",
            "data-tree-window-length": length,
          })];
          if (selector.endsWith(' [role="treeitem"][id]')) return rows.map(row => visible("", { id: `panel:artifact/${row.rowId}` }));
          if (selector.includes("document.tree")) return [visible("")];
          return (selected?.fields ?? []).map(text => visible(text));
        },
      }, signal, locale);
    };
    const valid = inspectionCases.filter(row => row.locale === locale && row.expect !== null);
    expect(await read(valid)).toEqual(valid.map((row, index) => ({ index, ...row.expect })));
    for (const row of inspectionCases.filter(row => row.locale === locale && row.expect === null)) {
      await expect(read([row])).rejects.toThrow("selected step identity and kind");
    }
  }
});
