import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { readCompletedSimulationMeters } from "./files";
import { COMPLETE } from "./lib";
import fixture from "./run-meter-observation.fixture.json" with { type: "json" };

test("only meters within the completed run are accepted", () => {
  for (const row of fixture) {
    const dom = new JSDOM('<div role="tree"><div id="view/energy-simulation-live-region"></div></div><aside></aside>', {runScripts: "outside-only"});
    try {
      const doc = dom.window.document;
      const region = doc.getElementById("view/energy-simulation-live-region")!;
      const parent = row.flat ? region.parentElement! : region;
      const decoration = doc.createElement("span");
      decoration.setAttribute("aria-hidden", "true");
      decoration.textContent = "Status";
      const label = doc.createElement("span");
      label.dataset.slot = "tree-label";
      label.textContent = row.state;
      region.append(decoration, label);
      const add = (name: string, value: string) => {
        if (!value) return null;
        const element = doc.createElement("span");
        element.id = "view/" + name;
        element.textContent = value;
        parent.appendChild(element);
        return element;
      };
      const identity = add("energy-run", row.observed);
      add("energy-meter-heating", row.heating);
      add("energy-meter-cooling", row.cooling);
      doc.querySelector("aside")!.textContent = row.outside;
      if (row.outside) expect(/Heating\D{0,40}\d/u.test(doc.body.textContent!) && /Cooling\D{0,40}\d/u.test(doc.body.textContent!)).toBe(true);
      const read = dom.window.eval(`(${readCompletedSimulationMeters.toString()})`);
      expect(read(identity, {id: row.expected, completion: COMPLETE.source}), row.name).toEqual(row.accepted);
    } finally { dom.window.close(); }
  }
});
