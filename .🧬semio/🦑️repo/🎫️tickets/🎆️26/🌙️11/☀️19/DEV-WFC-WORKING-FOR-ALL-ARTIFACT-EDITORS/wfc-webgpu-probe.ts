import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await (await browser.newContext({ locale: "en-US" })).newPage();
  const faults: string[] = [];
  page.on("pageerror", error => faults.push("pageerror " + error.message));
  page.on("console", message => { if (message.type() === "error") faults.push("console " + message.text()); });
  await page.route("https://wfc-probe.invalid/", route => route.fulfill({ contentType: "text/html", body: "<!doctype html><title>blank</title><canvas id=c></canvas>" }));
  await page.goto("https://wfc-probe.invalid/");
  const probe = await page.evaluate(async () => {
    const gpu = (navigator as unknown as { gpu?: { requestAdapter(): Promise<{ info?: { vendor?: string; architecture?: string }; features: Set<string> } | null> } }).gpu;
    const adapter = gpu ? await gpu.requestAdapter() : null;
    const canvas = document.getElementById("c") as HTMLCanvasElement;
    return { userAgent: navigator.userAgent, secure: window.isSecureContext, hasGpu: gpu !== undefined, adapter: adapter !== null, vendor: adapter?.info?.vendor ?? null, architecture: adapter?.info?.architecture ?? null, canvas2d: canvas.getContext("2d") !== null, locale: navigator.language };
  });
  console.log(JSON.stringify({ version: browser.version(), options: browserLaunchOptionsV1(), probe, faults }));
  if (!probe.hasGpu || !probe.adapter || faults.length > 0) process.exitCode = 1;
} finally { await browser.close(); }
