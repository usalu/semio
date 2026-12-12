import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import "../../☀️15/DEV-PROCESS-REACT-E2E/browser-tooling";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const target = new URL(process.argv[2] ?? "http://127.0.0.1:6422/");
const limit = Number(process.argv[3] ?? 0);
if (!Number.isSafeInteger(limit) || limit < 0) throw Error("A nonnegative contribution count is required");
const excluded = process.argv.find(value => value.startsWith("--exclude="))?.slice("--exclude=".length) ?? "";
const included = process.argv.find(value => value.startsWith("--include="))?.slice("--include=".length) ?? "";
const ordered = process.argv.includes("--sort");
const clockDivisor = Number(process.argv.find(value => value.startsWith("--clock-divisor="))?.slice("--clock-divisor=".length) ?? 1);
if (!Number.isSafeInteger(clockDivisor) || clockDivisor < 1) throw Error("A positive clock divisor is required");
const pad = Number(process.argv.find(value => value.startsWith("--pad="))?.slice("--pad=".length) ?? 0);
if (!Number.isSafeInteger(pad) || pad < 0) throw Error("A nonnegative padding extent is required");
target.searchParams.set("example", "demo");
target.searchParams.set("role", "editor");
const downloadsPath = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(downloadsPath, { recursive: true });
const browser = await launchBrowserV1({ downloadsPath });
try {
  const page = await browser.newPage({ locale: "en-US" });
  let patched = false;
  let failed = false;
  await page.route(url => decodeURIComponent(url.pathname).includes("contributions-refresh/"), async route => {
    const response = await route.fetch();
    const body = await response.text();
    const source = "return scopedContributionsJson;";
    if (!body.includes(source)) {
      await route.fulfill({ response });
      return;
    }
    const probe = `const shaped = JSON.parse(scopedContributionsJson); const include = ${JSON.stringify(included)}; if (${ordered}) shaped.sort((a, b) => a.pluginId.localeCompare(b.pluginId)); const subset = shaped.filter(row => row.pluginId !== ${JSON.stringify(excluded)} && (!include || row.pluginId === include)).slice(0, ${limit}); const json = JSON.stringify(subset); const bytes = new TextEncoder().encode(json).length; const padding = Math.max(0, ${pad} - bytes); console.info("process-contribution-probe", subset.map(row => row.pluginId).join(","), new TextEncoder().encode(scopedContributionsJson).length, bytes + padding); return json + " ".repeat(padding);`;
    patched = true;
    await route.fulfill({ response, body: body.replace(source, probe) });
  });
  if (process.argv.includes("--observe-host") || clockDivisor > 1) {
    await page.context().route(url => decodeURIComponent(url.pathname).endsWith("/🏭️process/🌉️bridge.js"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const source = "const detail = hostShim.__takeActorFault();";
      if (!body.includes(source)) throw Error("The Process bridge did not contain the expected diagnostic path");
      const probe = 'console.warn("process-host-probe", JSON.stringify({ deadlineRemainingUs: String(originalSource.deadlineUs - originalSource.operationClockUs()), budgetFuel: turn.budgetFuel, callerFuel: budget.fuel, remainingFuel: originalSource.fuelRemaining, remainingGrant: originalSource.retainedRemaining, spent: originalSource.physicalSpent, receipt: failure?.payload }, (_, value) => typeof value === "bigint" ? String(value) : value));';
      let traced = body.replace(source, `${source} ${probe}`);
      if (clockDivisor > 1) {
        const clock = "hostShim.__bindOriginalClock(operationClockUs);";
        if (!traced.includes(clock)) throw Error("The Process bridge did not bind the expected clock");
        traced = traced.replace(clock, `const probeClockOrigin = operationClockUs(); hostShim.__bindOriginalClock(() => probeClockOrigin + (operationClockUs() - probeClockOrigin) / ${clockDivisor}n);`);
        console.log(`process-host-probe: slowing clock by ${clockDivisor}`);
      }
      await route.fulfill({ response, body: traced });
    });
  }
  page.on("console", message => {
    const line = message.text();
    if (/process-(contribution|host)-probe|receiving scope refused|setContributions command failed|setActiveExample/u.test(line)) console.log(line);
    if (line.includes("receiving scope refused")) failed = true;
  });
  await page.goto(target.href);
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  const demo = await page.getByText("Drill Dowel Hole", { exact: true }).waitFor({ timeout: 35000 }).then(() => true, () => false);
  if (!patched) throw Error("The contribution producer was never intercepted");
  console.log(JSON.stringify({ limit, refused: failed, demo }));
} finally {
  await browser.close();
}
