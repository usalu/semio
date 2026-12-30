/** 🛠️ The mounted hook answers with the shared app tool; SQLite decides the same rows independently. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { WindowActiveUtilityContext, activeInputReaderV1, beginActiveInput } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import * as source from "../window-utility.ts";
import rows from "./shared-tool.json" with { type: "json" };

const cell = ([value, generation]: (string | number | null)[]) => ({ read: () => ({ value: value as string | null, generation: generation as number }) });

for (const row of rows) test(row.name, () => {
  const value = { surfaceId: row.foreign ? "other" : "pane", utilityId: undefined, read: activeInputReaderV1(cell(row.utility)), readTool: activeInputReaderV1(cell(row.tool)) };
  const Pane = () => source.useWindowUtilitySourceV1("pane", row.scene, "select").activeUtility;
  expect(renderToStaticMarkup(createElement(WindowActiveUtilityContext.Provider, { value }, createElement(Pane)))).toBe(row.expected);
  using db = new Database(":memory:");
  const oracle = db.query("select case when ?1 then ?6 else coalesce(?2, ?4, case when ?3 > 0 or ?5 > 0 then 'select' end, ?6) end as value");
  expect((oracle.get(row.foreign ? 1 : 0, row.utility[0]!, row.utility[1]!, row.tool[0]!, row.tool[1]!, row.scene) as { value: string }).value).toBe(row.expected);
});

test("a gesture waits for the tool only while no utility decides", () => {
  const tool = cell(["brush", 1]), register = (utility: (string | number | null)[]) => ({ surfaceId: "pane", utilityId: undefined, read: activeInputReaderV1(cell(utility)), readTool: activeInputReaderV1(tool) });
  expect(source.windowUtilityPendingV1(register([null, 0]))).toBe(false);
  const settle = beginActiveInput(tool);
  expect(source.windowUtilityPendingV1(register([null, 0]))).toBe(true);
  expect(source.windowUtilityPendingV1(register(["eraser", 1]))).toBe(false);
  settle();
  expect(source.windowUtilityPendingV1(register([null, 0]))).toBe(false);
});
