/** 🧊️ An independent XML reader checks the shared frozen-pane vectors. */
import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {JSDOM} from "jsdom";

test("the neutral worksheet pane fixtures agree with XML and frozen axis counts", () => {
  const cases = readFileSync(new URL("./frozen-grid-fixture.tsv", import.meta.url), "utf8").trimEnd().split("\n");
  expect(cases.length).toBeGreaterThanOrEqual(7);
  for (const line of cases) {
    const fields = line.split("\t");
    expect(fields).toHaveLength(7);
    const [name, state, x, y, rows, columns, xml] = fields;
    const dom = new JSDOM(xml!, {contentType: "application/xml"});
    try {
      const pane = dom.window.document.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "pane").item(0);
      expect(pane).not.toBeNull();
      expect(pane!.getAttribute("state")).toBe(state!);
      expect(pane!.getAttribute("xSplit")).toBe(x === "-" ? null : x!);
      expect(pane!.getAttribute("ySplit")).toBe(y === "-" ? null : y!);
      if (state === "split") expect([rows, columns]).toEqual(["-", "-"]);
      else {
        const axis = (value: string | null, maximum: number) => {
          if (value === null) return 0;
          const n = Number(value);
          if (!Number.isInteger(n) || n < 0 || n > maximum) throw Error(`invalid axis ${name}`);
          return n;
        };
        expect([Number(rows), Number(columns)]).toEqual([axis(pane!.getAttribute("ySplit"), 1048576), axis(pane!.getAttribute("xSplit"), 16384)]);
      }
    } finally {dom.window.close();}
  }
});
