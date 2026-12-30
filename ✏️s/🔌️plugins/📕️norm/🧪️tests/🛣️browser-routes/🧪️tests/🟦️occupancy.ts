/** 🕰️ Verifies the DIN V 18599-10 occupancy schedule choice selects, reports its label and clears in hosted EN/DE.
 * @see ../../../🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🕰️occupancy-profile/📚️catalogue.json */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { normRouteBaseUrlV1, normRouteChromiumV1, normRouteRootV1, openNormRoutePageV1, openReadyNormShellV1, selectNormRoutesV1, waitForExampleCommit } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const standard = join(normRouteRootV1(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any");
const catalogue = JSON.parse(readFileSync(join(standard, "🧬️schema/🕰️occupancy-profile/📚️catalogue.json"), "utf8")) as { profiles: readonly { key: string; labelEn: string; labelDe: string }[] };
const meta = readFileSync(join(standard, "✏️editor/🏷️field-meta/🦀️.rs"), "utf8");
const profile = catalogue.profiles.find(entry => entry.key === "individualOffice2018")!;
const cases = [
  { locale: "en", artifact: "Artifact", properties: "Properties", zone: "Living", label: profile.labelEn, none: "No occupancy profile", field: "Occupancy profile" },
  { locale: "de", artifact: "Artefakt", properties: "Eigenschaften", zone: "Wohnen", label: profile.labelDe, none: "Kein Nutzungszeitprofil", field: "Nutzungszeitprofil" },
] as const;

test("the occupancy choice offers every catalogue schedule in both languages", () => {
  expect(catalogue.profiles).toHaveLength(43);
  for (const entry of catalogue.profiles) expect(meta).toContain(`choice("${entry.key}", "${entry.labelEn}", "${entry.labelDe}")`);
  for (const item of cases) expect(meta).toContain(`"${item.none}"`);
});

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din18599");
const served = origin === undefined || !selected ? test.skip : test;

for (const item of cases) served("DIN occupancy schedule is selected and cleared through the zone property field in " + item.locale, async () => {
  const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
  try {
    const page = await openNormRoutePageV1(browser, { locale: item.locale, viewport: { width: 1440, height: 1000 } });
    const shell = await openReadyNormShellV1(page, origin!, "din18599");
    const skip = shell.locator('[id="ui.introduction.skip"]');
    if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
    const pickerSelector = '[data-layered-pane="din18599"] [id="playground.navbar.fixture"]';
    const picker = page.locator(pickerSelector);
    const previous = Number(await picker.getAttribute("data-example-commit-sequence") ?? 0);
    await picker.click({ timeout: policy.actionWaitMs });
    await page.getByRole("option").and(page.locator('[data-value="cooled-office"]')).click({ timeout: policy.actionWaitMs });
    await waitForExampleCommit(page, pickerSelector, "cooled-office", previous);
    const text = (name: string) => shell.getByText(name, { exact: true }).filter({ visible: true }).first();
    const entity = text(item.zone);
    if (!await entity.isVisible()) await text(item.artifact).click({ timeout: policy.actionWaitMs });
    await entity.click({ timeout: policy.actionWaitMs });
    const key = "norm-inputs.zones[id=zone-living].occupancyProfile";
    const field = shell.locator(`[data-ui-node-key$=${JSON.stringify(key)}]`);
    if (!await field.isVisible()) await text(item.properties).click({ timeout: policy.actionWaitMs });
    const choice = field.getByRole("combobox");
    await choice.waitFor({ timeout: policy.actionWaitMs });
    expect(await choice.getAttribute("aria-label")).toContain(item.field);
    await field.getByText(item.none, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
    await choice.click({ timeout: policy.actionWaitMs });
    await page.getByRole("option").and(page.locator(`[data-value="${profile.key}"]`)).click({ timeout: policy.actionWaitMs });
    await field.getByText(item.label, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
    await choice.click({ timeout: policy.actionWaitMs });
    await page.getByRole("option").and(page.locator('[data-value="none"]')).click({ timeout: policy.actionWaitMs });
    await field.getByText(item.none, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
  } finally { await browser.close(); }
}, policy.shellWaitMs + 20 * policy.actionWaitMs);
