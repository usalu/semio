import { createServer } from 'vite';
import { chromium, firefox, webkit } from 'playwright';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️rich-link-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-rich-link'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const engines={chromium,firefox,webkit},selected=process.env.NOTE_PREVIEW_ENGINE??'chromium',engine=engines[selected];if(!engine)throw Error('Unknown engine '+selected);if(!existsSync(engine.executablePath()))throw Error('Browser not installed: '+selected);
const temp=path.join(ticket,'🗑️generated','browser-tmp');await mkdir(temp,{recursive:true});process.env.TMPDIR=temp;const isolatedRoot=selected==='firefox'&&process.platform==='darwin'?await mkdtemp(path.join(temp,'firefox-')):undefined;const isolatedHome=isolatedRoot?path.join(isolatedRoot,'home'):undefined;if(isolatedHome)await mkdir(isolatedHome);
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});console.log(JSON.stringify({engine:selected}));
const key = process.platform === "darwin" ? "Meta" : "Control";
async function selectBody(editor) {
  await editor.evaluate((element) => {
    element.focus();
    const text = element.querySelector("div").firstChild;
    const range = document.createRange();
    range.setStart(text, 1);
    range.setEnd(text, 2);
    const selection = document.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
  });
}

async function open(seeded = false) {
  const context = await browser.newContext();
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(String(error)));
  await page.goto(base + (seeded ? "?existing=1" : ""), { waitUntil: "networkidle", timeout: 45000 });
  const editor = page.getByRole("textbox", { name: "Block text" });
  await editor.waitFor();
  if (!seeded) await selectBody(editor);
  return { context, page, editor, errors, field: page.getByRole("textbox", { name: "Link URL" }) };
}

async function fillLink(field, url) {
  await field.fill(url);
  await field.press("Enter");
}

{
  const { context, page, editor, field, errors } = await open(true);
  const anchor = editor.locator("a");
  await anchor.evaluate((link) => document.getSelection().collapse(link.firstChild, 0));
  await page.keyboard.press(key + "+k");
  await fillLink(field, "https://example.com/again");
  assert.equal(await anchor.getAttribute("href"), "https://example.com/again");
  await page.keyboard.press(key + "+z");
  assert.equal(await anchor.getAttribute("href"), "https://example.org/revised");

  await anchor.evaluate((link) => document.getSelection().collapse(link.firstChild, 0));
  await page.keyboard.press(key + "+k");
  await page.getByRole("button", { name: "Remove link" }).click();
  assert.equal(await anchor.count(), 0);
  assert(await editor.evaluate((element) => element === document.activeElement));
  await page.keyboard.press(key + "+z");
  const surviving = await anchor.count();
  console.log(JSON.stringify({ case: "seeded link remove undo", surviving, html: await editor.innerHTML() }));
  assert.equal(surviving, 1);
  assert.deepEqual(errors, []);
  await context.close();
}

{
  const { context, page, editor, field, errors } = await open();
  await page.getByRole("button", { name: "Link", exact: true }).click();
  await fillLink(field, "javascript:alert(1)");
  assert.equal(await field.getAttribute("aria-invalid"), "true");
  assert.equal(await editor.locator("a").count(), 0);
  await field.press("Escape");
  assert.equal(await page.evaluate(() => getSelection().toString()), "b");
  assert.equal(await page.evaluate(() => globalThis.linkCommitted?.length ?? 0), 0);
  console.log("PASS toolbar invalid and escape range");

  await page.keyboard.press(key + "+k");
  await fillLink(field, "https://example.com/");
  const anchor = editor.locator("a");
  assert.equal(await anchor.textContent(), "b");
  assert.equal(await anchor.getAttribute("href"), "https://example.com/");
  await page.keyboard.press(key + "+z");
  assert.equal(await anchor.count(), 0);
  console.log("PASS shortcut link native undo");

  await selectBody(editor);
  await page.keyboard.press(key + "+k");
  await fillLink(field, "https://example.com/");
  await anchor.evaluate((link) => document.getSelection().collapse(link.firstChild, 0));
  await page.keyboard.press(key + "+k");
  assert.equal(await field.inputValue(), "https://example.com/");
  await fillLink(field, "https://example.org/revised");
  assert.equal(await anchor.count(), 1, await editor.innerHTML());
  assert.equal(await anchor.getAttribute("href"), "https://example.org/revised");
  await anchor.evaluate((link) => document.getSelection().collapse(link.firstChild, 0));
  await page.keyboard.press(key + "+k");
  await page.getByRole("button", { name: "Remove link" }).click();
  assert.equal(await anchor.count(), 0);
  assert(await editor.evaluate((element) => element === document.activeElement), "editor owns native undo after link removal");
  await page.keyboard.press(key + "+z");
  const groupedUndo = await anchor.count() === 0;
  if (groupedUndo) {
    assert.equal(selected, "webkit");
    assert.equal(await editor.textContent(), "abc");
    await selectBody(editor);
    await page.keyboard.press(key + "+k");
    await fillLink(field, "https://example.org/revised");
  }
  assert.equal(await anchor.getAttribute("href"), "https://example.org/revised");
  await page.keyboard.press(key + "+Enter");
  const commits = await page.evaluate(() => globalThis.linkCommitted);
  assert.equal(commits.length, 1);
  assert(commits[0].some((paragraph) => paragraph.runs.some((run) => run.text === "b" && run.link === "https://example.org/revised")));
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ case: "existing link replace/remove and one exact commit", groupedUndo }));
  await context.close();
}

{
  const { context, page, editor, field, errors } = await open();
  await editor.evaluate((element) => { document.getSelection().collapse(element.querySelector("div").firstChild, 1); });
  await page.keyboard.press(key + "+k");
  const url = "https://example.org/at-caret";
  await fillLink(field, url);
  const anchor = editor.locator("a");
  assert.equal(await anchor.count(), 1, await editor.innerHTML());
  assert.equal(await anchor.getAttribute("href"), url);
  assert.equal(await anchor.textContent(), url);
  assert.equal(await editor.textContent(), "a" + url + "bc");
  assert.deepEqual(errors, []);
  console.log("PASS inserted a visible link at an empty selection");
  await context.close();
}

{
  const { context, page, editor, field, errors } = await open();
  await page.keyboard.press(key + "+k");
  await field.fill("https://example.com/draft");
  await page.getByRole("button", { name: "Outside" }).click();
  assert.equal(await editor.locator("a").count(), 0);
  assert.equal(await page.evaluate(() => globalThis.linkCommitted?.length ?? 0), 1);
  assert.deepEqual(errors, []);
  console.log("PASS leaving the editor commits only the block text");
  await context.close();
}
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync("/bin/chmod",["-R","-P","-N",isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
