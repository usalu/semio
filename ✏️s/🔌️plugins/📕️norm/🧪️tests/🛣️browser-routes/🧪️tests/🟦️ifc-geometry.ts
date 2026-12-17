/** 📦️ Downloads the selected ISO 16757 static box through the hosted geometry actions. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import stepTopology from "../🧫️fixtures/step-box-topology.json" with { type: "json" };
import { openNormRoutePageV1, normRouteBaseUrlV1, normRouteChromiumV1, selectNormRoutesV1, waitForExampleCommit } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const served = origin === undefined || !selectNormRoutesV1(routeCases.routes).some(route => route.id === "iso16757") ? test.skip : test;
const pickerSelector = '[data-layered-pane="iso16757"] [id="playground.navbar.fixture"]';

const formats = {
  ifc: { action: { en: "Download IFC geometry", de: "IFC-Geometrie herunterladen" }, maximumBytes: 2_048 },
  step: { action: { en: "Download STEP geometry", de: "STEP-Geometrie herunterladen" }, maximumBytes: 64 * 1024 },
} as const;

const boxAxisLengths = [0.15, 0.1, 0.2] as const;

function expectIfcBox(text: string): void {
  expect(text).toContain("FILE_SCHEMA(('IFC4'));");
  expect(text).toContain("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)");
  expect(text).toContain("IFCCSGSOLID(");
  expect(text).toContain("IFCREPRESENTATIONMAP(");
  const dimensions = text.match(/IFCBLOCK\(#[0-9]+,([^,]+),([^,]+),([^)]+)\)/);
  expect(dimensions?.slice(1).map(Number)).toEqual([...boxAxisLengths]);
}

function stepBoxHasClosedShell(text: string): boolean {
  const solids = [...text.matchAll(/^#\d+\s*=\s*MANIFOLD_SOLID_BREP\('',\s*#(\d+)\);/gm)];
  const shells = [...text.matchAll(/^#(\d+)\s*=\s*CLOSED_SHELL\('',\s*\(((?:\s*#\d+,)*\s*#\d+)\)\);/gm)];
  const faces = [...text.matchAll(/^#(\d+)\s*=\s*ADVANCED_FACE\(/gm)].map(([, id]) => id);
  if (solids.length !== 1 || shells.length !== 1 || faces.length !== 6) return false;
  const [shell] = shells;
  if (solids[0]?.[1] !== shell?.[1] || !shell?.[2]) return false;
  const linked = [...shell[2].matchAll(/#(\d+)/g)].map(([, id]) => id);
  return linked.length === 6 && new Set(linked).size === 6 && faces.every(id => linked.includes(id))
    && new Set(faces).size === 6;
}

test("the STEP box receipt requires its six faces to belong to the one exported shell", () => {
  using db = new Database(":memory:");
  const accepted = db.query<{ accepted: number | null }, [string]>(`
    with input(body) as (values (?1)),
         solids as (select value as id from input, json_each(body, '$.roots')),
         shells as (select json_extract(value, '$.id') as id, value as shell from input, json_each(body, '$.shells')),
         records as (select value as id from input, json_each(body, '$.faces')),
         linked as (select value as id from shells, json_each(shell, '$.faces'))
    select (select count(*) from solids) = 1
       and (select count(*) from shells) = 1
       and (select id from solids) = (select id from shells)
       and (select count(*) from records) = 6 and (select count(distinct id) from records) = 6
       and (select count(*) from linked) = 6 and (select count(distinct id) from linked) = 6
       and not exists(select id from records except select id from linked) as accepted
  `);
  for (const row of stepTopology) {
    const text = [
      ...row.roots.map((id, i) => `#${110 + i} = MANIFOLD_SOLID_BREP('',#${id});`),
      ...row.shells.map(shell => `#${shell.id} = CLOSED_SHELL('',(${shell.faces.map(id => `#${id}`).join(",")}));`),
      ...row.faces.map(id => `#${id} = ADVANCED_FACE('',(#10),#11,.T.);`),
    ].join("\n");
    expect(Boolean(accepted.get(JSON.stringify(row))?.accepted), row.id).toBe(row.expected);
    expect(stepBoxHasClosedShell(text), row.id).toBe(row.expected);
  }
});

function expectStepBox(text: string): void {
  expect(text).toContain("FILE_SCHEMA(('CONFIG_CONTROL_DESIGN'));");
  expect(text).toContain("SI_UNIT($,.METRE.)");
  expect(stepBoxHasClosedShell(text)).toBe(true);
  const points = new Map(Array.from(text.matchAll(/#(\d+)\s*=\s*CARTESIAN_POINT\('',\(([^)]+)\)\);/g),
    ([, id, coordinates]) => [id, coordinates!.split(",").map(Number)]));
  const vertices = Array.from(text.matchAll(/VERTEX_POINT\('',\s*#(\d+)\);/g), ([, id]) => points.get(id));
  expect(vertices).toHaveLength(8);
  expect(vertices.every(point => point?.length === 3 && point.every(Number.isFinite))).toBe(true);
  for (const [axis, expected] of boxAxisLengths.entries()) {
    const ordinates = vertices.map(point => point![axis]!);
    expect(Math.min(...ordinates)).toBeCloseTo(0, 9);
    expect(Math.max(...ordinates)).toBeCloseTo(expected, 9);
  }
}

for (const [locale, example] of [["en", "IFC box"], ["de", "IFC-Quader"]] as const) {
  for (const format of ["ifc", "step"] as const) {
    served(`the selected ISO box downloads as ${format.toUpperCase()} in ${locale}`, async () => {
      const { action, maximumBytes } = formats[format];
      const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
      try {
        const page = await openNormRoutePageV1(browser, { locale, acceptDownloads: true, viewport: { width: 1440, height: 1000 } });
        const faults: string[] = [];
        page.on("pageerror", error => faults.push(error.message));
        page.on("crash", () => faults.push("renderer crashed"));
        page.on("console", message => { if (message.type() === "error" || new RegExp(policy.faultPattern, "u").test(message.text())) faults.push(message.text()); });
        await page.goto(new URL("#iso16757", origin!).href, { waitUntil: "commit" });
        const shell = page.locator('[data-shell-id="iso16757"][data-shell-ready]');
        await shell.waitFor({ timeout: policy.shellWaitMs });
        const skip = shell.locator('[id="ui.introduction.skip"]');
        if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
        const picker = page.locator(pickerSelector);
        const before = Number(await picker.getAttribute("data-example-commit-sequence")) || 0;
        await picker.click({ timeout: policy.actionWaitMs });
        await page.getByRole("option", { name: example, exact: true }).click({ timeout: policy.actionWaitMs });
        await waitForExampleCommit(page, pickerSelector, "ifc-box", before);
        const mode = page.locator('[data-layered-pane="iso16757"] [id="playground.navbar.modes.product"]');
        await mode.click({ timeout: policy.actionWaitMs });
        await mode.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: policy.actionWaitMs });
        await shell.locator('[data-ui-node-key="iso16757-symbolic.geom-ifc-box"]').getByRole("textbox").waitFor({ timeout: policy.actionWaitMs });
        const downloadOutcome = page.waitForEvent("download", { timeout: policy.actionWaitMs }).then(
          download => ({ download } as const),
          error => ({ error } as const),
        );
        await shell.getByRole("button", { name: action[locale], exact: true }).click({ timeout: policy.actionWaitMs });
        const outcome = await downloadOutcome;
        if ("error" in outcome) throw outcome.error;
        const download = outcome.download;
        expect(download.suggestedFilename()).toBe(`geometry.${format}`);
        const stream = await download.createReadStream();
        if (!stream) throw new Error("Download stream was unavailable");
        const chunks: Uint8Array[] = [];
        let length = 0;
        for await (const chunk of stream) {
          length += chunk.length;
          expect(length).toBeLessThanOrEqual(maximumBytes);
          chunks.push(chunk);
        }
        expect(length).toBeGreaterThan(0);
        const bytes = Buffer.concat(chunks, length);
        const text = bytes.toString("utf8");
        expect(text.startsWith("ISO-10303-21;\n")).toBe(true);
        expect(text.endsWith("END-ISO-10303-21;\n")).toBe(true);
        if (format === "ifc") expectIfcBox(text);
        else expectStepBox(text);
        expect(faults).toEqual([]);
      } finally { await browser.close(); }
    }, policy.shellWaitMs + 6 * policy.actionWaitMs + policy.pickerWaitMs);
  }
}
