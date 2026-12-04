import assert from "node:assert/strict";
import { timeTravelScenarioV1 as seeded } from "./fem2d-history-seeded-scenario.mjs";
import { page } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🧠️state/🟦️.ts";
import { verdict } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🧾️report/🟦️.ts";
import { consoleRows } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🎧️console/🟦️.ts";
import { waitUntil } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🔬️probe/🟦️.ts";
import { allHistoryRows, documentEntries, expandEntry, openHistory, treeWindow } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/📜️history/🟦️.ts";
import { readEditor } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🖊️editor/🟦️.ts";
import { band, pressBand, finalizeDialog, dialogChoose, dialogFillName } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🎗️band/🟦️.ts";
import { beginEditOf, exitSession, isCurrentAlternative, readAlternatives } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🧵️history-session/🟦️.ts";

const documentRows = async () => documentEntries(await allHistoryRows()).sort((a, b) => Number(a.key) - Number(b.key));
const labels = async () => (await documentRows()).map(row => row.label);

async function expectEventually(read, matches, description, milliseconds = 60000) {
  const result = await waitUntil(read, matches, milliseconds, 400);
  assert.ok(result.ok, description + ": " + JSON.stringify(result.value).slice(0, 1000));
  return result.value;
}

async function draftAndReview(mutationKey, value, { inputLabel, verdictPrefix, item }) {
  const opened = await beginEditOf(mutationKey);
  assert.equal(opened.band?.stage, "editing");
  await readEditor();
  const input = page.getByRole("textbox", { name: inputLabel, exact: true });
  try { await input.waitFor({ state: "visible", timeout: 120000 }); } catch (error) { console.log(JSON.stringify({ editorInputs: await treeWindow("framework.history.editor.inputs"), opened })); throw error; }
  const prior = await input.inputValue();
  assert.notEqual(prior, value);
  await input.fill(value);
  await input.press("Tab");
  await expectEventually(() => input.inputValue(), shown => shown === value, "The draft should retain the name");
  assert.equal((await band())?.stage, "editing");
  verdict(verdictPrefix + "-name-draft", true, { prior, value });
  const firstAcceptMessage = consoleRows.length;
  await pressBand("accept", "button");
  const accepted = await expectEventually(async () => ({
    review: await band(),
    refusal: consoleRows.slice(firstAcceptMessage).find(row => /\bhistoryEditAccept refused:/u.test(row.text))?.text,
  }), outcome => outcome.refusal !== undefined || (outcome.review?.stage === "reviewing" && Boolean(outcome.review.review)), "The unchanged downstream " + item + " should replay", 90000);
  assert.equal(accepted.refusal, undefined, accepted.refusal);
  const { review } = accepted;
  assert.equal(review.review, "ready", review.text);
  verdict(verdictPrefix + "-replay-reviews-the-later-item", true, { value, review: review.review });
}

async function switchToAlternative(key) {
  const rows = await expectEventually(readAlternatives, all => all.some(row => row.key === key), "The alternative should be visible before switching");
  const target = rows.find(row => row.key === key);
  const row = page.locator("[id=" + JSON.stringify(target.id) + "]");
  await row.hover({ timeout: 10000 });
  await row.getByRole("button", { name: "Switch", exact: true }).click({ timeout: 10000 });
  await expectEventually(readAlternatives, all => all.some(row => row.key === key && isCurrentAlternative(row)), "The selected alternative should become active", 180000);
}

async function expectProjectedName(mutationKey, name, inputLabel) {
  const opened = await beginEditOf(mutationKey);
  assert.equal(opened.band?.stage, "editing");
  await readEditor();
  const input = page.getByRole("textbox", { name: inputLabel, exact: true });
  await input.waitFor({ state: "visible", timeout: 120000 });
  await expectEventually(() => input.inputValue(), shown => shown === name, "The active alternative should project its edited name");
  assert.ok((await exitSession()).ok, "Opening the draft for inspection should close without an edit");
}

async function finalize(mode, name) {
  await pressBand("finalize", "button");
  const dialog = await expectEventually(finalizeDialog, Boolean, "The finalize dialog should open");
  assert.ok(dialog.overwrite && dialog.submit && dialog.name);
  if (mode === "submit") assert.equal(await dialogFillName(name), name);
  assert.ok(await dialogChoose(mode));
  await expectEventually(band, state => state === null, "Finalizing should close the session");
}

export function finalizingHistoryScenario(seed, config) {
  return {
    ...seed,
    steps: {
      async 24(state) {
        assert.ok(state.seed.before >= 1);
        assert.equal(state.seed.after, state.seed.before + 2);
        assert.ok(await openHistory());
        const initial = await documentRows();
        const created = initial.filter(row => row.label.startsWith(config.creationLabel));
        assert.equal(created.length, 2);
        const older = created[0];
        const mutation = await expectEventually(async () => (await expandEntry(older.id)).mutations.find(row => row.label === older.label), Boolean, "The older " + config.item + " creation should expose its mutation");
        await draftAndReview(mutation.key, "Edited " + config.item, config);
        await finalize("overwrite");
        const overwritten = await expectEventually(labels, rows => rows.some(label => /History edit/u.test(label)), "Overwrite should append a history edit");
        verdict(config.verdictPrefix + "-overwrite-recorded", true, { history: overwritten });
        const alternativeName = "FEM " + config.item + " edit alternative";
        await draftAndReview(mutation.key, "Alternative " + config.item, config);
        await finalize("submit", alternativeName);
        const alternatives = await expectEventually(readAlternatives, rows => rows.length === 2 && rows.some(row => row.text.includes(alternativeName) && isCurrentAlternative(row)) && rows.some(row => !isCurrentAlternative(row)), "The new alternative should activate and retain the prior one");
        const current = alternatives.find(isCurrentAlternative);
        const previous = alternatives.find(row => !isCurrentAlternative(row));
        verdict(config.verdictPrefix + "-named-alternative-recorded", true, { previous: previous.key, active: current.key });
        await switchToAlternative(previous.key);
        await expectProjectedName(mutation.key, "Edited " + config.item, config.inputLabel);
        await switchToAlternative(current.key);
        await expectProjectedName(mutation.key, "Alternative " + config.item, config.inputLabel);
        verdict(config.verdictPrefix + "-alternative-round-trip", true, { previous: previous.key, active: current.key });
      },
    },
    async afterSteps() {},
  };
}

export const timeTravelScenarioV1 = finalizingHistoryScenario(seeded, {
  item: "region",
  creationLabel: "Create region ",
  inputLabel: "Plate region · Name",
  verdictPrefix: "fem2d",
});
