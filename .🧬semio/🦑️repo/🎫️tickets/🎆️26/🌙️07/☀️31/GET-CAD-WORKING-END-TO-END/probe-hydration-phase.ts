import { boot, chromium, observeArchiveLoads, readArchiveLoads, session } from "./journey-kit.ts";

const browser = await chromium.launch();
const run = await session(browser, "en");
const witness = Promise.withResolvers<string>();
const funded = process.env.CAD_HYDRATION_FUNDED_PROBE === "1";
let nextWait: string | null = null;
run.page.on("console", message => {
  const line = message.text();
  if (!line.includes("document load stalled")) return;
  if (funded) nextWait = line;
  else if (/stage=member-open\.history\.\d{7}\b/u.test(line)) witness.resolve(line);
});
try {
  await observeArchiveLoads(run.page);
  const started = boot(run);
  void started.catch(error => { if (!funded) witness.reject(error); });
  const deadline = Date.now() + 85_000;
  let loads = await readArchiveLoads(run.page).catch(() => []);
  while (funded && Date.now() < deadline && !loads.some(load => load.terminal?.state === "ready") && !nextWait) {
    await run.page.waitForTimeout(500);
    loads = await readArchiveLoads(run.page).catch(() => []);
  }
  const trace = funded ? nextWait : await Promise.race([witness.promise, new Promise<null>(resolve => setTimeout(resolve, 85_000, null).unref())]);
  loads = await readArchiveLoads(run.page).catch(() => loads);
  if (trace) console.log(trace);
  console.log(JSON.stringify({ trace, loads, faults: run.faults.slice(-12) }));
  if (funded ? !loads.some(load => load.terminal?.state === "ready") : !trace) process.exitCode = 1;
} finally {
  await browser.close();
}
