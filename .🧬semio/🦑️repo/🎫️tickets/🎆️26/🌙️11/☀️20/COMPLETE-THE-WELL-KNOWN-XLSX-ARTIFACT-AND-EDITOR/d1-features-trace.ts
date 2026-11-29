import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {foreignZip, formulaWorkbook, strictWorkbook} from "./e2e-fixture.ts";

const [locale = "en", serve = "http://127.0.0.1:6072/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/e2e/features-" + locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {value, sheetLabels, openSheet, setCell, stagedAction, editDetails, partIndex, save, cachedValue, gridSnapshot} = workbook(s);
const pubs: string[] = [];
await page.route(/tree-windows/, async route => {
  const res = await route.fetch(); let body = await res.text();
  body = body.replace("reporter?.publish(sourceRef.current, requests, viewportRows);", 'console.log("TWPUB " + JSON.stringify(requests.map(r => r.nodeKey.split("\\u241f").map(x => x.slice(-6)).join(">") + ":" + r.rows)) + " vr=" + viewportRows); reporter?.publish(sourceRef.current, requests, viewportRows);');
  await route.fulfill({response: res, body});
});
page.on("console", m => { if (m.text().startsWith("TWPUB")) pubs.push(m.text().slice(0, 1500)); });
const num = (text: string) => locale === "de" ? text.replace(".", ",") : text;
const strict = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧪️tests/🧫️fixtures/🔒️reuse-marketplaces-strict.xlsx");
const owners = () => page.evaluate(() => (window as unknown as {__semioOsCatalogProbe?: {spawned: {appId: string}[]}}).__semioOsCatalogProbe?.spawned.map(x => x.appId) ?? []);

const formulas: [string, string, unknown][] = [
  ["C1", "=AVERAGE(A1:A3)", 4], ["C2", '=IF(A1>1,"big","small")', "big"], ["C3", "=1/0", "#DIV/0!"], ["C4", "=FOO(1)", "#NAME?"],
  ["C5", "=ROUND(2/3,2)", 0.67], ["C6", '=CONCATENATE("a",A1)', "a4"], ["C7", "=MAX(A1:A3)-MIN(A1:A3)", 2], ["C8", "=COUNTA(A1:A3,E1)", 4],
  ["C9", '=IFERROR(1/0,"err")', "err"], ["C10", "=AND(TRUE,NOT(FALSE))", true], ["C11", '=LEN(UPPER("abc"))&LOWER("X")', "3x"], ["C12", "=ABS(-3)^2", 9],
  ["C13", "=PRODUCT(A1:A2)", 12], ["C14", "=COUNT(A1:A3)", 3], ["C15", "=OR(A1>5,A2>5)", false], ["C16", "=Other!A1*2", 42], ["C17", "=SUM(B1:B3)", 24],
  ["F1", "=A1+A2", 7], ["F2", "=A1-A2", 1], ["F3", "=A1*A2", 12], ["F4", "=A1/A2", 4 / 3], ["F5", "=A1^A2", 64], ["F6", "=A1&A2", "43"], ["F7", "=A1=A2", false], ["F8", "=A1<>A2", true],
  ["F9", "=A1<A2", false], ["F10", "=A1>A2", true], ["F11", "=A1<=A3", true], ["F12", "=A1>=A3", false], ["F13", "=-A1", -4], ["F14", "=-A1^2", 16], ["F15", "=2^3^2", 64], ["F16", "=10-4-3", 3],
  ["F17", "=1+2*3", 7], ["F18", "=50%", 0.5], ["F19", '="a"<"B"', true], ["F20", '=CONCAT("x",A1,"y")', "x4y"],
  ["G1", "=#REF!+1", "#REF!"], ["G2", "=SUM(#REF!,1)", "#REF!"],
];
const afterRemoval: [string, string, unknown] = ["G3", "=Scratch!A1+1", "#REF!"];
const placed = new Set(["A1", "B1", "E1", "A2", "B2", "A3", "B3"]);
const columnOf = (ref: string) => [...ref.replace(/\d+/, "")].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0), rowOf = (ref: string) => Number(ref.replace(/^[A-Z]+/, ""));
const at = (ref: string) => ({row: [...new Set([...placed].map(rowOf))].sort((a, b) => a - b).indexOf(rowOf(ref)), cell: [...placed].filter(r => rowOf(r) === rowOf(ref)).sort((a, b) => columnOf(a) - columnOf(b)).indexOf(ref)});
const put = (ref: string, text: string, shown = text) => { placed.add(ref); return setCell("Calc", ref, text, shown); };
const mod = process.platform === "darwin" ? "Meta" : "Control";
const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };
const sheetJson = (name: string) => JSON.stringify({kind: "element", name: "sheet", attrs: [{name: "name", value: name}], children: []});
const calculationSource = readFileSync(join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🦀️.rs"), "utf8");
const implemented = [...new Set([...calculationSource.matchAll(/^\s+("[A-Z][A-Z0-9.]*"(?: \| "[A-Z][A-Z0-9.]*")*) =>/gm)].flatMap(m => [...m[1]!.matchAll(/"([A-Z0-9.]+)"/g)].map(x => x[1]!)))];
const same = (a: unknown, b: unknown) => typeof b === "number" ? near(a, b) : typeof b === "boolean" || typeof a === "boolean" ? String(a).toUpperCase() === String(b).toUpperCase() : String(a) === String(b);

try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  record("open:formulas", opened.opened.length > 0 && (await owners()).includes("s.stdio.xlsx@ecma-376/transitional#editor"), `windows=${opened.opened.length} notes=${JSON.stringify(opened.notes.slice(0, 1))}`);
  await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
  record("shared-formula:display", (await value("Calc", "B1")) === "=A1*2" && (await value("Calc", "B2")) === "=A2*2" && (await value("Calc", "B3")) === "=A3*2", `B1=${await value("Calc", "B1")} B2=${await value("Calc", "B2")} B3=${await value("Calc", "B3")}`);
  record("render:shared-string", (await value("Calc", "E1")) === "Label", `E1=${await value("Calc", "E1")}`);

  for (const [ref, text] of formulas) await put(ref, text);
  await put("D1", "TRUE", "true");
  await put("D2", "007", "7");
  await put("D3", "'007");
  await put("D4", num("0.1"), num("0.1"));
  await put("A1", "4");
  await shot("01-formulas");

  const exercised = formulas.map(f => f[1]).join(" ").toUpperCase();
  const missing = implemented.filter(name => !new RegExp(`\\b${name.replace(".", "\\.")}\\(`).test(exercised));
  record("functions:all-implemented-exercised", implemented.length >= 19 && missing.length === 0, `${implemented.length} implemented in the calculation module: ${implemented.join(",")}; not exercised: ${missing.join(",") || "none"}`);

  pubs.length = 0; const sheet1 = await partIndex("xl/worksheets/sheet1.xml"); console.log("SHEET1", sheet1); console.log("PARTS", pubs.length); pubs.length = 0; const cv = await cachedValue(sheet1, 0, 1); console.log("CACHED B1", cv); console.log(pubs.slice(0, 60).join("\n")); console.log("ITEMS", await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => ((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 20) + ":" + e.getAttribute("aria-expanded")).join(" | "))); await s.browser.close(); process.exit(0);
} finally { await s.browser.close().catch(() => undefined); }
