/** 🇩🇪️ The command search in a German interface: German words and tool names, and umlauts typed out. usage: german-search-run.mjs <url> */
import { check, close, shape, sleep } from "./checks-lib.mjs";

const url = process.argv[2];
const german = async s => {
  await s.open();
  await s.page.getByText("View", { exact: true }).first().click(); await sleep(700);
  await s.page.locator("[role^=menuitem]").filter({ hasText: "Set Locale" }).first().click(); await sleep(1500);
  await s.page.getByRole("combobox", { name: "Language" }).click(); await sleep(800);
  await s.page.getByRole("option", { name: /Deutsch|German/ }).click(); await sleep(800);
  await s.page.getByText("Execute", { exact: true }).click();
  await sleep(5000);
  if (!await s.page.getByText("Ansicht", { exact: true }).count()) throw new Error("the interface did not turn German");
  /* back from the language form to the drawing, as a person would be */
  await s.settle(); await s.click(20, 250); await sleep(800);
};
const search = async (s, word) => {
  await s.page.locator("#cad-play-shape [data-slot=window-pane-chrome-toggle]").filter({ hasText: /Such/ }).first().click(); await sleep(600);
  await s.page.keyboard.type(word, { delay: 90 }); await sleep(900); await s.page.keyboard.press("Enter"); await sleep(2000);
};
const A = [95, 320], B = [215, 385];
const two = async s => { await german(s); await s.box(...A); await s.box(...B); await s.settle(); await s.click(20, 250); await s.click(...A); };
for (const word of ["gruppieren", "group"]) await check(url, `de "${word}"`, async s => {
  await two(s); await s.page.keyboard.down("Shift"); await s.click(...B); await s.page.keyboard.up("Shift");
  await search(s, word); await s.settle(); await s.click(20, 250); await s.click(...A); await sleep(800);
  const got = (await s.selected()).length;
  return got === 2 ? "ok (grouped)" : `FAILS: ${got} selected; ${/Unbekannt[^|]*/.exec(await s.said())?.[0] ?? "no \"unknown\" was said"}`;
});
for (const word of ["löschen", "loeschen", "duplizieren"]) await check(url, `de "${word}"`, async s => {
  await two(s); const had = await s.count(); await s.said();
  await search(s, word);
  return await s.count() !== had ? `ok (${had} → ${await s.count()})` : `FAILS: nothing changed; ${(await s.said()).slice(-160)}`;
});
for (const word of ["quader", "kugel", "linie", "zylinder", "kreis", "verschieben", "drehen"]) await check(url, `de "${word}"`, async s => {
  await german(s); await s.said();
  await search(s, word);
  const step = await s.step();
  return step !== "-" ? `ok (${step.slice(0, 60)})` : `FAILS: no tool step; ${(await s.said()).slice(-160)}`;
});
/* the wall is a tool of the Building window */
for (const word of ["wand", "wall"]) await check(url, `de "${word}" in Gebäude`, async s => {
  await german(s); await s.said();
  await s.page.locator("#cad-play-building [data-slot=window-pane-chrome-toggle]").filter({ hasText: /Such/ }).first().click(); await sleep(600);
  await s.page.keyboard.type(word, { delay: 90 }); await sleep(900); await s.page.keyboard.press("Enter"); await sleep(2500);
  const step = await s.page.evaluate(() => document.querySelector("#cad-play-building [data-slot='window-tool-step-text']")?.innerText ?? "-");
  return step !== "-" ? `ok (${step.slice(0, 60)})` : `FAILS: no tool step; ${/Unbekannt[^|]*/.exec(await s.said())?.[0] ?? "nothing said"}`;
});
await close();
