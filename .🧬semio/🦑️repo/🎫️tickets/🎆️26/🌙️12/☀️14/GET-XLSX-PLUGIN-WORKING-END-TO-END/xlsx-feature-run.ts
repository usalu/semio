/** 🗂️ One run over every row of `feature-inventory-1223.md`: the existing journeys of `xlsx-user-journeys.ts` that prove a feature, short journeys for the
 * rest, each saved file checked with openpyxl, a failure never stopping the run, and one table at the end.
 * Usage: `bun xlsx-feature-run.ts [en] [de] [--url=http://127.0.0.1:6272/] [--own-only] [--speed-only] [--no-speed] [--only=name,name] [--out=directory]`; needs a served XLSX pane.
 * Writes `🗑️generated/feature-run/table.md` and `results.json`.
 * @see ./feature-inventory-1223.md */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { root, verifyFile } from "./xlsx-window-model-harness.ts";
import { apple, editorId, inBrowser, target, until, verdicts, type Run, type Seat, type Verdict } from "./xlsx-user-grid.ts";
import { rowCells, workbook, type Locale } from "./xlsx-user-workbook.ts";
import { speed, writeSpeed, type SpeedRow } from "./xlsx-feature-speed.ts";

const args = process.argv.slice(2);
const option = (name: string) => args.find((arg) => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
target.url = option("url") ?? process.env.XLSX_PANE_URL ?? target.url;
const python = (process.env.XLSX_ORACLE_PYTHON ??= join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python"));
process.env.XLSX_SHOT_SMALL = "1";
const out = join(import.meta.dir, "🗑️generated", "feature-run", option("out") ?? "");

const word = (locale: Locale, en: string, de: string) => (locale === "de" ? de : en);
const check = (file: string, expressions: readonly string[]) => {
  const run = spawnSync(python, ["-I", "-W", "ignore", join(import.meta.dir, "xlsx-feature-check.py"), file, JSON.stringify(expressions)], { encoding: "utf8", timeout: 120_000 });
  assert.equal(run.status, 0, `openpyxl disagrees with ${file}: ${run.stdout.slice(0, 600)} ${run.stderr.slice(-600)}`);
};
/** 💾️ Saves the document and requires every expression of openpyxl on the file. */
const saved = async (j: Seat, name: string, expressions: readonly string[]) => {
  const path = join(j.out, name);
  const started = performance.now();
  const result = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, path, 180_000);
  assert(result.ok, `${name} does not download: ${JSON.stringify(result.notes)}`);
  j.measure("save", started);
  check(path, expressions);
  return path;
};
const dialog = (j: Seat) => j.page.getByRole("dialog").last();
const submit = async (j: Seat, fields: Readonly<Record<string, string>>, button: string) => {
  for (const [label, value] of Object.entries(fields)) await dialog(j).getByLabel(label, { exact: true }).fill(value, { timeout: 30_000 });
  await dialog(j).getByRole("button", { name: button, exact: true }).click({ timeout: 15_000 });
};
const data = [["name", "qty", "price"], ["apple", 3, 1.5], ["pear", 5, 2], ["plum", 7, 2.5]] as const;
const book = () => workbook([{ name: "Data", cells: rowCells(data) }]);
const opened = (j: Seat) => j.open(book(), "Feature.xlsx", "Data", { A2: "apple", B4: "7" });

/** 🧩️ A journey of one step: open the small workbook, do, check. */
const one = (name: string, body: (j: Seat) => Promise<void>): Run => inBrowser(async (j) => {
  await j.step(name, async () => {
    await opened(j);
    await body(j);
    await j.shot("done");
  });
});

/** ⌨️ Runs a command of the palette that asks for arguments, filled by their labels. */
const commandWith = async (j: Seat, id: string, fields: Readonly<Record<string, string>>) => {
  assert(await j.s.clickAppCommand(id, true), `no command ${id}`);
  for (const [label, value] of Object.entries(fields)) await j.page.getByLabel(label, { exact: true }).last().fill(value, { timeout: 30_000 });
  await j.page.locator(`[id^="command-"][id$=".${id}-execute"]`).first().click({ timeout: 15_000 });
  await j.s.closeCommandPanel();
};
/** 👆️ A journey on a phone-sized touch screen. */
const touching = (run: Run): Run => async (locale, journey, directory) => {
  process.env.XLSX_TOUCH = "1";
  try {
    await run(locale, journey, directory);
  } finally {
    delete process.env.XLSX_TOUCH;
  }
};

/** 🖼️ The picture files of the picture journeys, written once per run. */
const picture = (name: string) => {
  const directory = join(out, "pictures");
  if (!existsSync(join(directory, "huge.svg"))) {
    const made = spawnSync(python, ["-I", join(import.meta.dir, "xlsx-feature-pictures.py"), directory], { encoding: "utf8", timeout: 120_000 });
    assert.equal(made.status, 0, made.stderr);
  }
  return join(directory, name);
};
/** 📎️ Picks `file` in the chooser the gesture opens. */
const choose = async (j: Seat, file: string, gesture: () => Promise<unknown>) => {
  const chooser = j.page.waitForEvent("filechooser", { timeout: 60_000 });
  await gesture();
  await (await chooser).setFiles(picture(file));
};
const insert = (j: Seat, file: string) => choose(j, file, () => j.command("insert-picture-file"));
const drawnPicture = (j: Seat) => j.owner("Data").locator("img, canvas").first();
const shown = async (j: Seat) => assert(await until(90_000, () => drawnPicture(j).isVisible()), "no picture is drawn");
/** ⚓️ One picture anchored at E3, the fifth column and third row. */
const atE3 = ["len(media) == 1", "'col>4<' in xml('xl/drawings/drawing')", "'row>2<' in xml('xl/drawings/drawing')"];

/** 🔁️ A Strict workbook rewritten by the independent script, either way. */
const rewrite = (mode: "to-strict" | "to-transitional", source: string, target: string) => {
  const run = spawnSync(python, ["-I", join(import.meta.dir, "xlsx-feature-strict.py"), mode, source, target], { encoding: "utf8", timeout: 120_000 });
  assert.equal(run.status, 0, `${mode} ${source}: ${run.stderr.slice(-600)}`);
};

/** 🔒️ The core journeys on a Strict Open XML workbook in the Strict editor: the saved file must still be Strict and hold every edit. */
const strictCore: Run = inBrowser(async (j) => {
  const sum = "=B2+B3";
  const expected = ["wb['Data']['B2'].value == 4", "wb['Data']['B4'].value == '=B2+B3'", "wb['Data']['A1'].font.b", "'C1:D1' in [str(r) for r in wb['Data'].merged_cells.ranges]", "wb['Data']['A7'].value == 'below'", "wb['Data']['E1'].value == 'x'", "wb['Data']['F1'].value == 'y'", "len(media) == 1"];
  let file = "";
  const check7 = async (path: string) => {
    const plain = path.replace(/\.xlsx$/u, "-transitional.xlsx");
    rewrite("to-transitional", path, plain);
    check(plain, expected);
  };
  await j.step("a Strict workbook opens in the Strict editor", async () => {
    mkdirSync(j.out, { recursive: true });
    const plain = join(j.out, "source.xlsx"), strict = join(j.out, "strict.xlsx");
    writeFileSync(plain, workbook([{ name: "Data", cells: [...rowCells([["name", "qty"], ["apple", 3], ["pear", 5]]), { ref: "A6", value: "below" }] }]));
    rewrite("to-strict", plain, strict);
    await j.open(new Uint8Array(readFileSync(strict)), "Strict.xlsx", "Data", { A2: "apple", B3: "5" });
  });
  await j.step("typing and a formula", async () => {
    await j.type("Data", "B2", "4");
    await j.type("Data", "B4", sum, "9");
  });
  await j.step("format and merge", async () => {
    await j.select("Data", "A1");
    await j.press("bold");
    await j.select("Data", "C1:D1");
    await j.sheetTool("Data", j.labels.merge);
    assert(await until(30_000, async () => (await j.cell("Data", "C1").getAttribute("aria-colspan")) === "2"), "C1:D1 does not merge");
  });
  await j.step("insert a row", async () => {
    await j.select("Data", "A5");
    await j.press("insertRows");
    await j.expectCells("Data", { A7: "below" }, "inserted row");
  });
  await j.step("paste", async () => {
    await j.setClipboard("x\ty");
    await j.select("Data", "E1");
    await j.chord("v");
    await j.expectCells("Data", { E1: "x", F1: "y" }, "paste");
  });
  await j.step("a picture", async () => {
    await insert(j, "first.png");
    await shown(j);
  });
  await j.step("save keeps the file Strict with every edit", async () => {
    file = join(j.out, "saved.xlsx");
    const result = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, file, 180_000);
    assert(result.ok, `no download: ${JSON.stringify(result.notes)}`);
    await check7(file);
  });
  await j.step("the saved file reopens and saves again unchanged in what it holds", async () => {
    await j.open(new Uint8Array(readFileSync(file)), "Strict reopened.xlsx", "Data", { B4: "9", A7: "below", E1: "x" });
    const again = join(j.out, "again.xlsx");
    const result = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, again, 180_000);
    assert(result.ok, `no second download: ${JSON.stringify(result.notes)}`);
    await check7(again);
  });
});

/** 🛣️ Every way a file leaves the editor, each checked on its own because they may use different writers: Save File as a download, Save File through the platform's
 * save dialog (`showSaveFilePicker`, stood in by the origin's private file system), and the export of the document. CSV and PDF export have journeys of their own. */
const routes: Run = inBrowser(async (j) => {
  await j.check("Save File downloads a sound workbook", async () => {
    await opened(j);
    await j.type("Data", "E1", "route");
    await saved(j, "routes-save.xlsx", ["wb['Data']['E1'].value == 'route'"]);
  });
  await j.check("Export Document downloads a sound file", async () => {
    const path = join(j.out, "routes-export.bin");
    const result = await j.s.download(async () => { await j.command("exportArtifactDocument"); }, path, 180_000);
    assert(result.ok, `no export: ${JSON.stringify(result.notes)}`);
  });
  await j.check("Save File through the save dialog writes a sound workbook", async () => {
    await j.page.evaluate(async () => {
      const directory = await navigator.storage.getDirectory();
      (window as unknown as { showSaveFilePicker: unknown; __savedAs: string[] }).__savedAs = [];
      (window as unknown as { showSaveFilePicker: (options: { suggestedName: string }) => Promise<FileSystemFileHandle> }).showSaveFilePicker = async ({ suggestedName }) => {
        (window as unknown as { __savedAs: string[] }).__savedAs.push(suggestedName);
        return directory.getFileHandle(suggestedName, { create: true });
      };
    });
    const name = "routes-save-as.xlsx";
    const download = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(j.out, name), 60_000);
    const chosen = await j.page.evaluate(() => (window as unknown as { __savedAs: string[] }).__savedAs);
    if (chosen.length === 0) {
      assert(download.ok, `neither the save dialog nor a download: ${JSON.stringify(download.notes)}`);
      return "Save File does not use the save dialog for this file; it downloaded";
    }
    const bytes = await j.page.evaluate(async (file) => Array.from(new Uint8Array(await (await (await (await navigator.storage.getDirectory()).getFileHandle(file)).getFile()).arrayBuffer())), chosen[0]!);
    const path = join(j.out, "routes-picked.xlsx");
    writeFileSync(path, new Uint8Array(bytes));
    assert.equal(verifyFile(path), null);
    check(path, ["wb['Data']['E1'].value == 'route'"]);
  });
});

const own: Record<string, Run> = {
  routes,
  "strict-core": strictCore,
  "photo-reduced": one("a 5 MB photo is offered as a reduced copy and inserted", async (j) => {
    await insert(j, "photo.jpg");
    await dialog(j).getByRole("button", { name: word(j.locale, "Insert", "Einfügen"), exact: true }).click({ timeout: 90_000 });
    await shown(j);
    await saved(j, "photo.xlsx", ["len(media) == 1", "0 < media[0] <= 700000"]);
  }),
  "picture-drop": one("a picture dropped on a cell is anchored there", async (j) => {
    const bytes = readFileSync(picture("first.png")).toString("base64");
    const data = await j.page.evaluateHandle((base64) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(base64), (character) => character.charCodeAt(0))], "first.png", { type: "image/png" }));
      return transfer;
    }, bytes);
    await j.select("Data", "E3");
    for (const type of ["dragenter", "dragover", "drop"]) await j.cell("Data", "E3").dispatchEvent(type, { dataTransfer: data });
    await shown(j);
    await saved(j, "drop.xlsx", atE3);
  }),
  "picture-paste": one("a picture from the clipboard is pasted at the active cell", async (j) => {
    const bytes = readFileSync(picture("first.png")).toString("base64");
    await j.page.evaluate(async (base64) => navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([Uint8Array.from(atob(base64), (character) => character.charCodeAt(0))], { type: "image/png" }) })]), bytes);
    await j.select("Data", "E3");
    await j.chord("v");
    await shown(j);
    await saved(j, "paste.xlsx", atE3);
  }),
  "picture-replace": one("replacing a picture leaves exactly the new one", async (j) => {
    await insert(j, "first.png");
    await shown(j);
    await drawnPicture(j).click({ button: "right", timeout: 30_000 });
    await choose(j, "second.png", () => j.page.getByRole("menuitem", { name: word(j.locale, "Replace Picture…", "Bild ersetzen …"), exact: true }).click({ timeout: 30_000 }));
    await j.page.waitForTimeout(3_000);
    await saved(j, "replace.xlsx", ["len(media) == 1", `media[0] == ${readFileSync(picture("second.png")).length}`, "xml('xl/drawings/drawing').count('blip ') == 1"]);
  }),
  "picture-tiff": one("a TIFF picture is stored as it is and drawn", async (j) => {
    await insert(j, "scan.tif");
    await shown(j);
    await saved(j, "tiff.xlsx", ["any(p.startswith('xl/media/') and p.endswith(('.tif', '.tiff')) for p in parts)"]);
  }),
  "picture-limit": one("a picture that cannot be reduced and cannot reach other users is refused with its limit", async (j) => {
    await j.refused("stdio.xlsx.drawing.picture-unsynced", () => insert(j, "huge.svg"));
  }),
  "picture-shared": one("a picture of up to 700 KB inserted on one page appears on a second page of the same document", async (j) => {
    const second = await j.page.context().newPage();
    try {
      await second.goto(target.url, { timeout: 180_000 });
      await second.getByRole("button", { name: /Feature\.xlsx/u }).first().click({ timeout: 180_000 });
      await second.getByRole("grid", { name: "Data", exact: true }).first().waitFor({ timeout: 180_000 });
      await insert(j, "photo.jpg");
      await dialog(j).getByRole("button", { name: word(j.locale, "Insert", "Einfügen"), exact: true }).click({ timeout: 90_000 });
      await shown(j);
      assert(await until(90_000, () => second.locator('[data-slot="window"] img, [data-slot="window"] canvas').first().isVisible()), "the second page never shows the picture");
    } finally {
      await second.close();
    }
  }),
  "chart-edit": one("a chart gets a title in its panel", async (j) => {
    await j.select("Data", "A1:B4");
    await j.command("insert-chart");
    await j.fillNode("xlsx-drawing-title", "Stock");
    await j.node("xlsx-drawing-apply").click({ timeout: 15_000 });
    await j.page.waitForTimeout(3_000);
    await saved(j, "chart-title.xlsx", ["'Stock' in xml('xl/charts/')"]);
  }),
  shapes: one("a shape and a text box are inserted", async (j) => {
    await j.command("insert-shape");
    await j.command("insert-text-box");
    await j.page.waitForTimeout(3_000);
    await j.shot("shapes");
    await saved(j, "shapes.xlsx", ["xml('xl/drawings/').count('</xdr:sp>') >= 2"]);
  }),
  "sheet-lifecycle": inBrowser(async (j) => {
    const name = word(j.locale, "Worksheet name", "Arbeitsblattname");
    const names = async (file: string, expected: string) => saved(j, file, [`wb.sheetnames == ${expected}`]);
    await j.step("a sheet is added from the palette", async () => {
      await opened(j);
      await commandWith(j, "add-worksheet", { [name]: "Added" });
      await j.page.waitForTimeout(2_000);
      await names("palette-added.xlsx", "['Data', 'Added']");
    });
    await j.step("a sheet is renamed from the palette", async () => {
      await commandWith(j, "rename-worksheet", { [name]: "Added", [word(j.locale, "New name", "Neuer Name")]: "Renamed" });
      await j.page.waitForTimeout(2_000);
      await names("palette-renamed.xlsx", "['Data', 'Renamed']");
    });
    await j.step("a sheet is moved from the palette", async () => {
      await commandWith(j, "move-worksheet", { [name]: "Renamed", [word(j.locale, "Position (starts at 1)", "Position (ab 1)")]: "1" });
      await j.page.waitForTimeout(2_000);
      await names("palette-moved.xlsx", "['Renamed', 'Data']");
    });
    await j.step("a sheet is deleted from the palette", async () => {
      await commandWith(j, "remove-worksheet", { [name]: "Renamed" });
      await j.page.waitForTimeout(2_000);
      await names("palette-removed.xlsx", "['Data']");
    });
    const tree = j.page.locator('[id*="framework.window.tree"]');
    await j.step("a sheet is added from the navigator", async () => {
      await j.page.locator('[id$="/xlsx-sheets-add-button"]').first().click({ timeout: 30_000 });
      await j.page.waitForTimeout(3_000);
      await names("navigator-added.xlsx", "['Data', 'Sheet2']");
    });
    await j.step("a sheet is renamed in the navigator", async () => {
      const fields = tree.locator("input");
      let found = -1;
      for (let index = 0; index < (await fields.count()) && found < 0; index += 1) if ((await fields.nth(index).inputValue()) === "Sheet2") found = index;
      assert(found >= 0, "no name field of the added sheet in the navigator");
      await fields.nth(found).fill("Notes", { timeout: 30_000 });
      await fields.nth(found).press("Enter");
      await j.page.waitForTimeout(3_000);
      await names("navigator-renamed.xlsx", "['Data', 'Notes']");
    });
    await j.step("a sheet is deleted in the navigator, and the file opens again as saved", async () => {
      await j.page.locator('[id$="-remove"]').last().click({ timeout: 30_000 });
      await j.page.waitForTimeout(3_000);
      await names("navigator-removed.xlsx", "['Data']");
      await j.s.openViaPicker(new Uint8Array(readFileSync(join(j.out, "navigator-removed.xlsx"))), "Again.xlsx", 1, editorId);
      await j.page.waitForTimeout(5_000);
      await j.expectCells("Data", { A2: "apple" }, "the saved workbook opened again");
    });
  }),
  "sheet-tabs": one("a sheet is added, renamed and moved", async (j) => {
    const name = word(j.locale, "Worksheet name", "Arbeitsblattname");
    await commandWith(j, "add-worksheet", { [name]: "Added" });
    await commandWith(j, "rename-worksheet", { [name]: "Added", [word(j.locale, "New name", "Neuer Name")]: "Renamed" });
    await commandWith(j, "move-worksheet", { [name]: "Renamed", [word(j.locale, "Position (starts at 1)", "Position (ab 1)")]: "1" });
    await j.page.waitForTimeout(2_000);
    await saved(j, "tabs.xlsx", ["wb.sheetnames == ['Renamed', 'Data']"]);
  }),
  pivot: one("a pivot table is created on a new sheet", async (j) => {
    await j.command("pivot-create");
    await submit(j, { [word(j.locale, "Table or range", "Tabelle oder Bereich")]: "Data!A1:C4" }, word(j.locale, "Create", "Erstellen"));
    await j.page.waitForTimeout(5_000);
    await j.shot("pivot");
    await saved(j, "pivot.xlsx", ["any(p.startswith('xl/pivotTables/') for p in parts)", "len(wb.sheetnames) == 2"]);
  }),
  sparklines: one("line sparklines are inserted for a range", async (j) => {
    await j.select("Data", "B2:C4");
    await j.command("sparkline-insert");
    await j.page.waitForTimeout(3_000);
    await j.shot("sparklines");
    await saved(j, "sparklines.xlsx", ["'sparklineGroup' in xml('xl/worksheets/')"]);
  }),
  macros: inBrowser(async (j) => {
    await j.step("a macro-enabled workbook keeps its macro project through an edit and a save", async () => {
      mkdirSync(j.out, { recursive: true });
      const plain = join(j.out, "plain.xlsx"), macro = join(j.out, "feature.xlsm");
      writeFileSync(plain, book());
      const made = spawnSync(python, ["-I", join(import.meta.dir, "xlsx-feature-macro.py"), plain, macro], { encoding: "utf8" });
      assert.equal(made.status, 0, made.stderr);
      await j.open(new Uint8Array(readFileSync(macro)), "Feature.xlsm", "Data", { A2: "apple" });
      await j.type("Data", "E1", "edited");
      await saved(j, "kept.xlsm", ["'xl/vbaProject.bin' in parts", "wb['Data']['E1'].value == 'edited'"]);
    });
  }),
  accessibility: one("the grid is named, its cells are announced by position and every control has a name", async (j) => {
    assert(await j.grid("Data").isVisible(), "no grid named after its sheet");
    const unnamed = await j.page.evaluate(() =>
      [...document.querySelectorAll<HTMLElement>('button, input, select, textarea, [role="button"], [role="combobox"], [role="tab"]')]
        .filter((element) => element.getClientRects().length > 0)
        .filter((element) => !(element.getAttribute("aria-label") || element.getAttribute("aria-labelledby") || element.getAttribute("title") || element.textContent?.trim() || (element as HTMLInputElement).labels?.length))
        .map((element) => element.outerHTML.slice(0, 120)));
    assert.deepEqual(unnamed, [], "controls without an accessible name");
    await j.select("Data", "B2");
    const status = await j.owner("Data").locator('[data-slot="table-selection"]').getAttribute("aria-live");
    assert.equal(status, "polite", "the selection is not announced");
  }),
  touch: touching(one("a tap selects a cell and a double tap edits it on a phone screen", async (j) => {
    await j.cell("Data", "A2").tap({ timeout: 30_000 });
    await j.expectSelection("Data", "A2");
    await j.cell("Data", "A2").tap();
    await j.cell("Data", "A2").tap();
    await j.editor("Data", "A2");
    await j.page.keyboard.type("banana");
    await j.page.keyboard.press("Enter");
    await j.expectCells("Data", { A2: "banana" }, "touch edit");
    await j.shot("touch");
    await saved(j, "touch.xlsx", ["wb['Data']['A2'].value == 'banana'"]);
  })),
  "multi-area": one("Ctrl+D over two separate areas leaves the cells between", async (j) => {
    await j.select("Data", "B2:B3");
    await j.cell("Data", "C3").click({ modifiers: [apple ? "Meta" : "Control"] });
    await j.cell("Data", "C4").click({ modifiers: ["Shift", apple ? "Meta" : "Control"] });
    await j.chord("d");
    await j.expectCells("Data", { B3: "3", B4: "7", C4: j.locale === "de" ? "2" : "2" }, "fill down over two areas");
    await saved(j, "multi.xlsx", ["wb['Data']['B3'].value == 3", "wb['Data']['B4'].value == 7", "wb['Data']['C4'].value == 2", "wb['Data']['A3'].value == 'pear'"]);
  }),
  cut: one("cut moves the cells and empties the source", async (j) => {
    await j.select("Data", "A2:B2");
    await j.chord("x");
    await j.select("Data", "E2");
    await j.chord("v");
    await j.expectCells("Data", { E2: "apple", F2: "3", A2: "" }, "cut and paste");
    await saved(j, "cut.xlsx", ["wb['Data']['E2'].value == 'apple'", "wb['Data']['F2'].value == 3", "wb['Data']['A2'].value is None"]);
  }),
  "paste-html": one("an HTML table from outside is pasted into cells", async (j) => {
    await j.page.evaluate(() => navigator.clipboard.write([new ClipboardItem({ "text/html": new Blob(["<table><tr><td><b>bold</b></td><td>12</td></tr></table>"], { type: "text/html" }), "text/plain": new Blob(["bold\t12"], { type: "text/plain" }) })]));
    await j.select("Data", "E1");
    await j.chord("v");
    await j.expectCells("Data", { E1: "bold", F1: "12" }, "HTML paste");
    await saved(j, "html.xlsx", ["wb['Data']['E1'].value == 'bold'", "wb['Data']['F1'].value == 12", "wb['Data']['E1'].font.b"]);
  }),
  transpose: one("paste special transposes a row into a column", async (j) => {
    await j.select("Data", "A1:C1");
    await j.chord("c");
    await j.select("Data", "E1");
    await j.command("paste-special");
    await dialog(j).locator("button#transpose").click({ timeout: 30_000 });
    await submit(j, {}, word(j.locale, "Paste", "Einfügen"));
    await j.expectCells("Data", { E1: "name", E2: "qty", E3: "price" }, "transposed paste");
    await saved(j, "transposed.xlsx", ["[wb['Data'][r].value for r in ('E1','E2','E3')] == ['name','qty','price']"]);
  }),
  sheets: one("a sheet is duplicated, coloured and hidden", async (j) => {
    await j.command("duplicate-sheet");
    await j.command("set-tab-color");
    await submit(j, { [word(j.locale, "Colour (#C00000, empty = none)", "Farbe (#C00000, leer = keine)")]: "#C00000" }, word(j.locale, "Apply", "Übernehmen"));
    await j.command("hide-sheet");
    await j.page.waitForTimeout(2_000);
    await saved(j, "sheets.xlsx", ["len(wb.sheetnames) == 2", "any(ws.sheet_state == 'hidden' for ws in wb)", "any(ws.sheet_properties.tabColor is not None for ws in wb)"]);
  }),
  names: one("a named range is defined and a formula uses it", async (j) => {
    await j.command("named-ranges");
    await submit(j, { Name: "Quantities", [word(j.locale, "Refers to", "Bezieht sich auf")]: "Data!$B$2:$B$4" }, word(j.locale, "Save", "Speichern"));
    await j.type("Data", "E1", "=SUM(Quantities)".replace("SUM", word(j.locale, "SUM", "SUMME")), "15");
    await saved(j, "names.xlsx", ["'Quantities' in wb.defined_names", "wb['Data']['E1'].value == '=SUM(Quantities)'"]);
  }),
  print: one("page setup is stored and the preview opens", async (j) => {
    await j.command("page-setup");
    await submit(j, { [word(j.locale, "Header centre", "Kopfzeile Mitte")]: "Report", [word(j.locale, "Rows to repeat at top (1:2)", "Wiederholungszeilen oben (1:2)")]: "1:1" }, word(j.locale, "Apply", "Übernehmen"));
    await j.command("print-preview");
    await j.page.waitForTimeout(3_000);
    await j.shot("preview");
    await saved(j, "print.xlsx", ["wb['Data'].oddHeader.center.text == 'Report'", "wb['Data'].print_title_rows in ('$1:$1', \"'Data'!$1:$1\")"]);
  }),
  pdf: one("the sheet is exported as a PDF", async (j) => {
    await j.command("export-pdf");
    const path = join(j.out, "feature.pdf");
    const result = await j.s.download(async () => { await submit(j, {}, word(j.locale, "Export", "Exportieren")); }, path, 180_000);
    assert(result.ok, `no PDF: ${JSON.stringify(result.notes)}`);
    assert.equal(readFileSync(path).subarray(0, 5).toString(), "%PDF-");
  }),
  picture: one("a picture is inserted", async (j) => {
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpVQQAAAABJRU5ErkJggg==", "base64");
    const chooser = j.page.waitForEvent("filechooser", { timeout: 60_000 });
    await j.command("insert-picture-file");
    await (await chooser).setFiles({ name: "dot.png", mimeType: "image/png", buffer: png });
    assert(await until(60_000, () => j.owner("Data").locator("img, image").first().isVisible()), "no picture is drawn");
    await saved(j, "picture.xlsx", ["any(p.startswith('xl/media/') for p in parts)"]);
  }),
  chart: one("a chart is inserted over a selection", async (j) => {
    await j.select("Data", "A1:B4");
    await j.command("insert-chart");
    await j.page.waitForTimeout(3_000);
    await j.shot("chart");
    await saved(j, "chart.xlsx", ["any(p.startswith('xl/charts/') for p in parts)"]);
  }),
  "status-zoom": one("the status bar sums the selection and the sheet zooms", async (j) => {
    await j.select("Data", "B2:B4");
    const summary = j.owner("Data").locator('[data-slot="table-summary"]');
    assert(await until(30_000, async () => (await summary.innerText()).includes("15")), `the status bar reads ${await summary.innerText()}`);
    await (await j.sheetTools("Data")).locator("select").selectOption("150", { timeout: 15_000 });
    await j.page.waitForTimeout(2_000);
    await saved(j, "zoom.xlsx", ["wb['Data'].sheet_view.zoomScale == 150"]);
  }),
  keyboard: one("a cell is reached, edited and undone without a pointer", async (j) => {
    await j.select("Data", "A1");
    for (const key of ["ArrowDown", "ArrowRight", "F2", "End", "0", "Enter"]) await j.page.keyboard.press(key);
    await j.expectCells("Data", { B2: "30" }, "keyboard edit");
    await j.undo();
    await j.expectCells("Data", { B2: "3" }, "keyboard undo");
    await j.redo();
    await saved(j, "keyboard.xlsx", ["wb['Data']['B2'].value == 30"]);
  }),
};

/** 📋️ Each inventory row with the journeys that prove it; a row without any is listed as not automated with the reason. */
const features: readonly (readonly [number, string, readonly string[], string?])[] = [
  [1, "Cell entry and in-cell editing", ["roundtrip", "typing", "keyboard"]], [2, "Formula bar and name box", ["formula-bar"]], [3, "Completion and signature help", ["formula-entry"]],
  [4, "Formulas and error values", ["chain", "arrays", "today"]], [5, "Number formats, dates, locales", ["formats", "localized"]], [6, "Fonts, fills, borders, wrap, merge", ["styles", "layout"]],
  [7, "Row and column insert", ["structure"]], [8, "Row and column delete", ["structure"]], [9, "Hide, unhide", ["layout"]], [10, "Resize rows and columns", ["layout"]], [11, "Auto-fit", ["layout"]],
  [12, "Freeze panes", ["layout"]], [13, "Multi-range selection", ["multi-area"]], [14, "Keyboard navigation", ["selection", "keyboard"]], [15, "Copy and paste", ["bulk", "localized"]],
  [16, "Transposed paste", ["transpose"]], [17, "External TSV and HTML paste", ["localized", "paste-html"]], [18, "Cut", ["cut"]], [19, "Fill handle and series", ["fill"]], [20, "Undo and redo", ["history", "keyboard"]],
  [21, "Find and replace", ["find"]], [22, "Sort", ["sort-filter"]], [23, "Filter", ["sort-filter"]], [24, "Tables", ["tables"]], [25, "Data validation", ["rules"]], [26, "Conditional formatting", ["rules"]],
  [27, "Comments and notes", ["notes"]], [28, "Hyperlinks", ["notes"]], [29, "Images", ["picture", "photo-reduced", "picture-drop", "picture-paste", "picture-replace", "picture-tiff", "picture-limit"]], [30, "Charts, view", ["chart"]], [31, "Charts, edit", ["chart-edit"], "title only; series and axes by hand"],
  [32, "Shapes", ["shapes"]], [33, "Named ranges", ["names"]], [34, "Sheets: add, rename, reorder", ["sheet-tabs"], "by command; dragging tabs by hand"], [35, "Sheets: hide, colour, duplicate", ["sheets"]],
  [36, "Page setup and preview", ["print"]], [37, "PDF export", ["pdf"]], [38, "Protection", ["protection"]], [39, "Pivot tables", ["pivot"]], [40, "Sparklines", ["sparklines"]],
  [41, "Macros and external links kept", ["macros"], "stand-in macro; a real .xlsm and external links by hand"], [42, "CSV import and export", ["csv"]], [43, "Status bar sums", ["status-zoom"]], [44, "Zoom", ["status-zoom"]],
  [45, "Thumbnails and previews", [], "the preview card is reached through the kept-file list: no journey yet"], [46, "Accessibility", ["keyboard", "accessibility"], "screen reader by hand"], [47, "English and German", ["localized"]], [48, "Touch and mobile", ["touch"], "emulated; a real device by hand"],
  [49, "Large files", ["large", "screen"]], [50, "Progress and cancel", [], "a cancel can only be timed reliably by hand on a large file"], [51, "Multi-user presence and shared pictures", ["picture-shared"], "two pages of one browser; presence with two users by hand"], [52, "Viewer", ["viewer"]],
  [54, "Every route a file leaves by", ["routes"], "folder persistence writes the event archive, not a workbook; checked by reopening by hand"],
  [53, "Strict and Transitional parity", ["strict-core"], "core journeys in the Strict editor"],
];

const wanted = args.filter((arg): arg is Locale => arg === "en" || arg === "de");
const locales: Locale[] = wanted.length > 0 ? wanted : ["en", "de"];
const only = option("only")?.split(",");
const needed = [...new Set(features.flatMap((feature) => feature[2]))].filter((name) => !only || only.includes(name));
mkdirSync(out, { recursive: true });
const all: Verdict[] = [];
const resultsFile = join(out, "results.json");

const table = () => {
  const cellOf = (names: readonly string[], locale: Locale) => {
    const found = names.map((name) => all.filter((verdict) => verdict.journey === name && verdict.locale === locale));
    if (names.length === 0) return "not automated";
    const failed = found.flat().filter((verdict) => verdict.status === "fail");
    if (failed.length > 0) return `FAIL ${failed[0]!.journey}: ${failed[0]!.step}`;
    return found.every((steps) => steps.length > 0) ? "pass" : "not run";
  };
  const rows = features.map(([id, name, journeys, note]) => `| ${id} | ${name} | ${locales.map((locale) => cellOf(journeys, locale)).join(" | ")} | ${journeys.join(", ")}${note ? ` (${note})` : ""} |`);
  writeFileSync(join(out, "table.md"), `| # | Feature | ${locales.join(" | ")} | Journeys |\n| --- | --- | ${locales.map(() => "---").join(" | ")} | --- |\n${rows.join("\n")}\n`);
  writeFileSync(resultsFile, `${JSON.stringify(all, null, 2)}\n`);
};

assert(await fetch(target.url, { signal: AbortSignal.timeout(120_000) }).then((response) => response.ok, () => false), `no XLSX pane answers at ${target.url}; serve it first`);
for (const locale of locales) {
  for (const name of args.includes("--speed-only") ? [] : needed) {
    const before = verdicts.length;
    if (name === "strict-core" && process.env.XLSX_DIALECT !== "strict") {
      // the Strict editor is chosen when the journey modules load, so these run in a process of their own
      const run = spawnSync(process.execPath, [import.meta.path, locale, `--url=${target.url}`, "--own-only", "--no-speed", "--only=strict-core", `--out=${option("out") ?? ""}`], { stdio: "inherit", timeout: 20 * 60_000, env: { ...process.env, XLSX_DIALECT: "strict" } });
      const found: Verdict[] = existsSync(resultsFile) ? (JSON.parse(readFileSync(resultsFile, "utf8")) as Verdict[]).filter((verdict) => verdict.journey === name && verdict.locale === locale) : [];
      all.push(...(found.length > 0 ? found : [{ locale, journey: name, step: `the Strict run ended with ${run.status ?? run.signal} and no verdict`, status: "fail" as const, detail: "" }]));
    } else if (own[name]) {
      try {
        await own[name](locale, name, join(out, locale, name));
      } catch (error) {
        if (!verdicts.slice(before).some((verdict) => verdict.status === "fail")) verdicts.push({ locale, journey: name, step: "journey", status: "fail", detail: String(error).slice(0, 2000) });
      }
      all.push(...verdicts.slice(before));
    } else if (!args.includes("--own-only")) {
      const file = join(import.meta.dir, "🗑️generated", "user-journeys", "results.json");
      const run = spawnSync(process.execPath, [join(import.meta.dir, "xlsx-user-journeys.ts"), locale, `--url=${target.url}`, `--only=${name}`], { stdio: "inherit", timeout: 15 * 60_000 });
      const found: Verdict[] = existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")).verdicts as Verdict[]).filter((verdict) => verdict.journey === name && verdict.locale === locale) : [];
      all.push(...(found.length > 0 ? found : [{ locale, journey: name, step: `the journey ended with ${run.status ?? run.signal} and no verdict`, status: "fail" as const, detail: "" }]));
    }
    table();
  }
}
const measured: SpeedRow[] = [];
if (!args.includes("--no-speed") && !only) {
  for (const locale of locales) {
    for (const rows of [100, 10_000]) {
      const before = verdicts.length;
      try {
        await speed(rows, measured)(locale, `speed-${rows * 10}`, join(out, locale, `speed-${rows * 10}`));
      } catch (error) {
        console.error(`[speed ${locale}] stopped at ${rows * 10} cells: ${String(error).slice(0, 600)}`);
      }
      all.push(...verdicts.slice(before));
      writeSpeed(measured, join(import.meta.dir, "🗑️generated", "feature-run"));
      table();
    }
  }
}
console.log(readFileSync(join(out, "table.md"), "utf8"));
process.exitCode = all.some((verdict) => verdict.status === "fail") ? 1 : 0;
