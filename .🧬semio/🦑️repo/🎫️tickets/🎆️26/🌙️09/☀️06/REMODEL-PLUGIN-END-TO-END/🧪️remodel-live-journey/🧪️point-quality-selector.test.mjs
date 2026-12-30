import { test, expect } from "bun:test";
import { chromium } from "@playwright/test";
import { steps } from "./📜️journey.mjs";

test("point-quality journey locates and restores localized controls", async () => {
  const browser = await chromium.launch({ headless: true, executablePath: process.env.SEMIO_BROWSER_EXECUTABLE });
  try {
    for (const de of [false, true]) {
      const page = await browser.newPage();
      const labels = de ? ["Punktfarben", "Wie fotografiert", "Rückprojektionsfehler", "Anzahl Bilder"] : ["Point colours", "As photographed", "Reprojection error", "Number of pictures"];
      await page.setContent(`<div id="panel:remodeling.results/remodeling-results.sparse">${de ? "Dünne Punktwolke" : "Sparse point cloud"}: 10</div><button role="combobox" aria-label="${labels[0]}">${labels[1]}</button><div id="choices" hidden>${labels.slice(1).map((label, index) => `<div role="option" data-value="${index}">${label}</div>`).join("")}</div><div id="remodeling-model.point-legend" hidden></div>`);
      await page.evaluate(() => {
        const select = document.querySelector("[role=combobox]"), choices = document.querySelector("#choices"), legend = document.getElementById("remodeling-model.point-legend");
        select.onclick = () => { choices.hidden = false; };
        for (const option of choices.children) option.onclick = () => {
          select.textContent = option.textContent; choices.hidden = true;
          legend.hidden = option.dataset.value === "0";
          legend.textContent = option.dataset.value === "1" ? "Reprojection error: (1) (2) (3) (4)" : "Pictures per point: (4) (3) (2) (1)";
        };
      });
      const session = { page, show: async () => {}, idle: async () => {} };
      const result = await steps.find(step => step.id === "point-quality").run({ session });
      expect(result).toEqual({ sparse: 10, bins: { error: [1,2,3,4], views: [4,3,2,1] } });
      await page.close();
    }
  } finally { await browser.close(); }
});
