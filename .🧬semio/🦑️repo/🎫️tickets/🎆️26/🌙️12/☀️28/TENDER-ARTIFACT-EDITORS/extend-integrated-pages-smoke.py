from pathlib import Path
import os

p = Path(os.environ["T"], "verify-integrated-pages.mjs")
s = p.read_text()
a = 'const origin = new URL(process.argv[2]);'
assert s.count(a) == 1
s = s.replace(a, '''const tender = new URL("✏️s/🔌️plugins/📑️tender/", root);
const { layout } = await import(new URL("formats/pages.ts", tender));
const { validate } = await import(new URL("model.ts", tender));
const origin = new URL(process.argv[2]);''')
a = 'const browser = await chromium.launch({ channel: "chrome" });'
assert s.count(a) == 1
s = s.replace(a, a+'''

async function applyLayoutEdit(page, document) {
  const title = document.title + " · Layout edit";
  const copy = layout(validate(document), false);
  const titleStory = copy.stories.find(story => story.id === "tender-title");
  assert.ok(titleStory);
  titleStory.content = title;
  await page.keyboard.press("ControlOrMeta+p");
  const search = page.locator('input[id$="ui.search.input"]');
  await search.fill("Apply Tender Layout edits");
  const command = page.getByRole("option", { name: "Apply Tender Layout edits", exact: true });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), command.click()]);
  await chooser.setFiles({
    name: "edited.layout.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(copy)),
  });
  const visible = page.getByText(title, { exact: true }).first();
  await visible.waitFor({ state: "visible" });
  return visible;
}''')
a = '''      assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), id);
      console.log(file, "opened and reopened through Semio");'''
assert s.count(a) == 1
s = s.replace(a, a+'''
      if (file.endsWith(".tendering")) {
        const updated = await applyLayoutEdit(page, expected);
        await page.reload({ waitUntil: "domcontentloaded" });
        await updated.waitFor({ state: "visible" });
        assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), id);
        console.log(file, "applied and reopened with the Layout revision");
      }''')
p.write_text(s)
