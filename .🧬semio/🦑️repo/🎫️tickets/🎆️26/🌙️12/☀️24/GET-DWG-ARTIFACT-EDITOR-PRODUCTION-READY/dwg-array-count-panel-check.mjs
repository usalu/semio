import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { computeAccessibleName, getRole } from "dom-accessibility-api";

const [fixture, panelPath, commandPath] = process.argv.slice(2);
const [cases, panel, commands] = await Promise.all([Bun.file(fixture).json(),Bun.file(panelPath).text(),Bun.file(commandPath).text()]);
const window = new JSDOM().window;
const { document } = window;
try {
  assert.deepEqual(cases.map(row => row.name), ["rows", "columns", "count"]);
  for (const language of ["en", "de"]) {
    document.documentElement.lang = language;
    for (const row of cases) {
      assert.ok(commands.includes('"'+row.name+'" => options.'+row.name+' = checked_array_count(numeric()?, '+row.minimum+')?'));
      const label = document.createElement("label");
      const field = document.createElement("input");
      label.textContent = row[language];
      field.type = "text";
      field.value = row.value;
      label.append(field);
      document.body.append(label);
      assert.equal(getRole(field), "textbox");
      assert.equal(computeAccessibleName(field), row[language]);
      assert.equal(field.value, row.value);
      assert.ok(row[language].includes(language === "en" ? "whole number, minimum "+row.minimum : "ganze Zahl ab "+row.minimum));
    }
  }
  console.log("6 fixture text-box accessible names with validated array minima");
  const wiring = cases.filter(row => panel.includes('("'+row.name+'", '+JSON.stringify(row.en)+', '+JSON.stringify(row.de)+', options.'+row.name+'.to_string())'));
  assert.equal(wiring.length, cases.length, "each native array field must expose the fixture label");
  assert.ok(panel.includes('column.input(pick(locale, en, de), &value, "set-tool-option", &[("name", name)])'));
  assert.ok(panel.includes('ui::input(ui::InputKind::Text).value(text_of(value)?).commit(text_of("blur")?).try_label(text)'));
} finally {
  window.close();
}