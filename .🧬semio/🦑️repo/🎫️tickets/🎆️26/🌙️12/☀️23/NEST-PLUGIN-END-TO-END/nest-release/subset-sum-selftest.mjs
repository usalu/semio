import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectSubsetSum, SubsetSumInconclusive } from "./subset-sum-observation.mjs";
import { startNest } from "./mount-observation.mjs";

const fixture = JSON.parse(readFileSync(new URL("./subset-sum-cases.json", import.meta.url), "utf8"));
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
const html = scenario => `<!doctype html>
  <button onclick="panel('inspector')">Inspection</button><button onclick="panel('tools')">Tool runs</button>
  <section id="inspector">
    <select aria-label="Solver objective" data-ui-node-key="nest-nest3d-inspector.objective.control" onchange="choose(this.value)">
      <option value="minimiseExtent">Lowest height</option><option value="subsetSum">Subset sum (volume)</option>
    </select>
    ${["targetVolume", "workLimit", "stallRounds", "searchLanes", "seed"].map(key =>
      '<input data-ui-node-key="nest-nest3d-inspector.' + key + '.control" onblur="commit(\'' + key + '\',this.value)">'
    ).join("")}
  </section>
  <section id="tools" hidden>
    <div data-ui-node-key="framework.toolRun.ready" aria-label="Nest"><button onclick="startRun()">Start</button></div>
    <div data-ui-node-key="${fixture.runStatusKey}" id="status"></div>
  </section>
  <div data-slot="mode-dock-tab" data-window-id="nest3d-report"><button role="tab" aria-selected="false" onclick="showReport(this)">Report</button></div>
  <table id="report"></table>
  <script>
    const fixture = ${JSON.stringify(fixture)};
    const scenario = ${JSON.stringify(scenario)};
    const fields = { objective: "minimiseExtent", targetVolume: "", workLimit: "", stallRounds: "", searchLanes: "", seed: "0" };
    const field = key => document.querySelector('[data-ui-node-key="nest-nest3d-inspector.' + key + '.control"]');
    let running = false, reportOpened = false, capturedTarget;
    function panel(id) {
      document.getElementById("inspector").hidden = id !== "inspector";
      document.getElementById("tools").hidden = id !== "tools";
      for (const [key, value] of Object.entries(fields)) field(key).value = value;
    }
    function choose(value) {
      fields.objective = value;
      if (value === "subsetSum" && !fields.targetVolume && !scenario.withoutDefault) {
        fields.targetVolume = String(fixture.automaticTarget);
      }
      field("targetVolume").value = fields.targetVolume;
    }
    function commit(key, value) {
      if (running && scenario.ignoreLiveBudget && key in fixture.updatedBudget) return;
      fields[key] = value;
      if (!running || key !== "targetVolume") return;
      if (scenario.finishOnRetarget && Number(value) === fixture.updatedTarget) {
        document.querySelector("#status").textContent = "Complete, ready to finalize";
      }
      if (!scenario.staleReport) capturedTarget = value;
      requestAnimationFrame(paintReport);
    }
    function startRun() {
      running = true;
      capturedTarget = fields.targetVolume;
      document.querySelector("#status").textContent = "Running";
    }
    function showReport(tab) {
      reportOpened = true;
      tab.setAttribute("aria-selected", "true");
      paintReport();
    }
    function paintReport() {
      if (!reportOpened || !running || fields.objective !== "subsetSum") return;
      const packed = Number(capturedTarget) === fixture.updatedTarget && !scenario.overflow
        ? fixture.updatedPackedVolume : fixture.initialPackedVolume;
      document.querySelector("#report").innerHTML =
        "<tbody><tr><td>Best packed volume / target</td><td>" + packed.toFixed(2) + " / " + Number(capturedTarget).toFixed(2) +
        " mm³</td></tr><tr><td>Live placed copies</td><td>0</td></tr></tbody>";
    }
  </script>`;

try {
  for (const scenario of fixture.cases) {
    const page = await browser.newPage();
    page.setDefaultTimeout(1600);
    try {
      await page.setContent(html(scenario));
      const run = () => inspectSubsetSum(page, { startNest, liveTarget: scenario.live, startupTimeout: 1000 });
      if (scenario.outcome === "inconclusive") {
        await assert.rejects(run, SubsetSumInconclusive, scenario.name);
      } else if (scenario.outcome === "refused") {
        await assert.rejects(run, /Timeout/, scenario.name);
      } else {
        const result = await run();
        assert.equal(result.automaticTarget, fixture.automaticTarget);
        assert.equal(result.explicitTarget, fixture.explicitTarget);
        assert.equal(result.runStatusKey, fixture.runStatusKey);
        assert.match(result.report, new RegExp(String(fixture.explicitTarget)));
        if (scenario.live) {
          assert.equal(result.updatedTarget, fixture.updatedTarget);
          assert.equal(result.updatedSeed, fixture.updatedSeed);
          assert.deepEqual(result.updatedBudget, fixture.updatedBudget);
          assert.ok(result.samples.length >= 3 && result.samples.every(row => row.status === "Running"));
          assert.match(result.updatedReport, new RegExp(String(fixture.updatedTarget)));
        }
      }
      console.log(scenario.name);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
