// 🛡️ A step for session.ts: blocker g1-m15-427. A later read-back of an attached folder fails (damaged archive); the next autosave must not replace the file. Works only inside the test copy's data folder.
const data = `${globalThis.data ?? `${process.env.HOME}/.frz/planb-1223e/data`}`;
if (!data.startsWith(`${process.env.HOME}/.frz/`)) throw new Error("refused: the data folder must be a test copy under ~/.frz");
const files = async () => (await Bun.$`find ${data} -type f -newer ${data}/.marker`.text().catch(() => "")).split("\n").filter(Boolean);
await Bun.write(`${data}/.marker`, ""); await page.waitForTimeout(1500);
await driver.boot(); await driver.arm("w"); await driver.enter("0, 0"); await driver.enter("5<0"); await driver.idle(); await page.keyboard.press("ControlOrMeta+s"); await page.waitForTimeout(8000);
const written = await files(); log("written since start", written);
const archive = written.sort((a, b) => Bun.file(b).size - Bun.file(a).size)[0]; if (!archive) throw new Error("no document file was written");
await Bun.$`cp ${archive} ${archive}.before`;
const damaged = Buffer.concat([Buffer.from(await Bun.file(archive).arrayBuffer()).subarray(0, 64), Buffer.from("damaged-by-the-test")]); await Bun.write(archive, damaged);
await page.waitForTimeout(10000); await driver.arm("w"); await driver.enter("0, 2"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(10000);
const now = Buffer.from(await Bun.file(archive).arrayBuffer());
log(now.equals(damaged) ? "archive left alone" : "ARCHIVE OVERWRITTEN", "bytes", now.length, "of", damaged.length);
log("notices", await page.evaluate(() => [...document.querySelectorAll('[role="alert"],[role="status"]')].map((element) => element.innerText.trim()).filter(Boolean).slice(0, 4))); await shot("load-failed-folder");
