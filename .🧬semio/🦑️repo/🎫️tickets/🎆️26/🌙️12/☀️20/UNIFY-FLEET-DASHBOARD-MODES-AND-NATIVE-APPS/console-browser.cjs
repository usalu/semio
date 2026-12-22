const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");
const { chromium } = require("playwright");

const consolePath = path.join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console");
const html = fs.readFileSync(path.join(consolePath, "index.html"), "utf8")
  .replace(/\/\* ([a-z]+\.(?:js|css)) \*\//g, (_, file) => fs.readFileSync(path.join(consolePath,file),"utf8"));
const schema = JSON.parse(fs.readFileSync(path.join(consolePath, "contract.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile(schema);
const now = Date.now();
const state = {
  nodes: [{ id: "worker-01", at: now, os: "macOS", cpu: 26, memory: 54, power: 18,
    aiAccounts: [{provider:"codex",status:"signed-in",atMs:now,resetCredits:0,limits:[{name:"primary",usedPercent:72,windowMinutes:300,resetAt:now+60000,resetAvailable:false}]}],
    clients: ["codex"], projects: ["web"], accounts: ["lee"], programs: ["repo"], processes: [{ pid: 321, name: "test-job" }], blockers: ["Workspace lock"] }, { id: "worker-offline", at: now, error: "offline" }],
  localId: "worker-01", fleetAt: now, mesh:[{target:"worker-offline",at:now,ok:false}],
  outlets: [
    {id:"plug.0",device:"plug",channel:0,origin:"worker-01",watts:18,atMs:now,fresh:true,on:true,binding:"declared"},
    {id:"strip.1",device:"strip",channel:1,origin:null,watts:9,atMs:now-120000,fresh:false,on:true,binding:null}
  ],
  events: [{ at: now, node: "worker-01", kind: "prompt", detail: "Inspect this" }],
  samples: [{ at: now - 60_000, node: "worker-01", cpu: 18, memory: 51, power: 15 },
    { at: now, node: "worker-01", cpu: 26, memory: 54, power: 18 }],
  servers: [{ node: "worker-01", project: "web", url: "http://localhost:3000", pid: 456 }],
  clients: ["codex", "other-cli"], projects: ["web", "other-project"],
};

(async () => {
  assert.equal(validate(state), true, JSON.stringify(validate.errors));
  const channel = process.env.CONSOLE_BROWSER || (fs.existsSync(chromium.executablePath()) ? undefined : "chrome");
  const browser = await chromium.launch({ channel });
  try {
    const page = await browser.newPage({ locale: "en", viewport: { width: 1400, height: 900 } });
    page.setDefaultTimeout(7000);
    const actions = [];
    let reject = false;
    const snapshots = [];
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.route("http://console.test/**", async route => {
      const request = route.request();
      const url = new URL(request.url());
      if (url.pathname === "/") return route.fulfill({ contentType: "text/html", body: html, headers: {
        "Content-Security-Policy": "default-src 'none'; script-src 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'none'",
      } });
      if (url.pathname !== "/" && !url.pathname.startsWith("/api/")) {
        return route.fulfill({ response: await page.request.get((process.env.STYLE_HOST || "http://127.0.0.1:7820") + url.pathname) });
      }
      if (reject) return route.fulfill({ status: 401, json: { error: "unauthorized" } });
      assert.equal(request.headers().authorization, "Bearer fixture-token");
      if (url.pathname === "/api/state") {
        if (url.searchParams.has("at")) snapshots.push(Number(url.searchParams.get("at")));
        return route.fulfill({ json: state });
      }
      const action = request.postDataJSON();
      assert.equal(validate(action), true, JSON.stringify(validate.errors));
      actions.push(action);
      return route.fulfill({ json: { message: "Accepted" } });
    });
    await page.goto("http://console.test/#token=fixture-token");
    await page.getByText("26%", { exact: true }).first().waitFor();
    await page.evaluate(() => document.fonts.ready);
    const capture = name => page.screenshot({path: path.join(__dirname, "🗑️generated", name + ".png")});
    await capture("shell");
    const machines = page.locator('[data-grid="machines"]');
    const order = machines.locator('[data-sort="machine"]');
    await order.click();
    assert.equal(await machines.locator('tbody [data-node]').first().innerText(),"worker-01");
    await order.click();
    assert.equal(await machines.locator('tbody [data-node]').first().innerText(),"worker-offline");
    await machines.locator('[data-sort="cpu"]').click();
    assert.equal(await machines.locator('tbody [data-node]').last().innerText(),"worker-offline");
    await machines.locator('[data-sort="cpu"]').click({button:"right"});
    await page.getByRole("menuitemcheckbox",{name:"CPU",exact:true}).click();
    assert.equal(await machines.locator('[data-sort="cpu"]').isVisible(),false);
    await machines.locator("[data-columns]").click();
    await page.getByRole("menuitem",{name:"Reset columns"}).click();
    await machines.locator("[data-all]").check();
    await page.locator("#selection-menu").click();
    await page.getByRole("menuitem",{name:"History · 2"}).waitFor();
    await page.getByRole("menuitem",{name:"Clear selection"}).click();
    await machines.locator("tbody tr").first().click({button:"right"});
    await page.getByRole("menuitem",{name:/^History/}).click();
    assert.equal(await page.locator("#matches").innerText(),"1 / 2");
    await page.locator("#clear-filters").click();
    await page.locator('[data-view="overview"]').click();
    await page.locator("#fleet-query").fill("lee repo");
    assert.equal(await page.locator("#matches").innerText(), "1 / 2");
    await page.locator("#more-filters").click();
    await page.locator('[data-filter="usage"]').selectOption("limited");
    assert.equal(await page.locator("#matches").innerText(), "0 / 2");
    await page.locator("#clear-filters").click();
    await page.locator("#more-filters").click();
    assert.equal(await page.locator("#matches").innerText(), "2 / 2");
    const plot = page.locator("[data-chart-plot]");
    await plot.press("ArrowLeft");
    await page.locator(".telemetry-tooltip").getByText("worker-01", {exact:true}).waitFor();
    await plot.press("Escape");
    await page.locator('[data-view="aiAccounts"]').click();
    await page.locator("meter[value='72']").waitFor();
    assert.match(await page.locator("#view").innerText(),/Reset unavailable/);
    await page.locator("[data-account]").click();
    await page.locator("#account-panel[open]").waitFor();
    await page.locator("#account-panel header button").click();
    await page.locator("#account-panel").waitFor({state:"hidden"});
    await page.locator('[data-view="overview"]').click();
    assert.ok(await page.evaluate(() => document.querySelector(".brand img")?.naturalWidth > 0 &&
      ["Anta","Share Tech Mono"].every(family => [...document.fonts].some(face => face.family.replaceAll('"', "") === family && face.status === "loaded")) &&
      document.querySelector("#nav").getBoundingClientRect().top < 10 &&
      document.querySelector("#toolbar").getBoundingClientRect().bottom === innerHeight));
    await page.getByLabel("Theme", {exact:true}).selectOption("dark");
    assert.equal(await page.evaluate(() => getComputedStyle(document.body).backgroundColor), "rgb(0, 17, 23)");
    await capture("night");
    await page.getByLabel("Theme", {exact:true}).selectOption("light");
    assert.equal(await page.evaluate(() => getComputedStyle(document.body).backgroundColor), "rgb(247, 243, 227)");
    assert.equal(new URL(page.url()).hash, "");
    const divider = page.getByRole("separator", {name: "Recent activity"});
    const width = () => page.locator(".feed").evaluate(element => element.clientWidth);
    const original = await width();
    await divider.press("ArrowLeft");
    assert.ok(await width() > original);
    await page.reload();
    await divider.waitFor();
    assert.ok(await width() > original);
    await divider.dblclick();
    assert.equal(await width(), original);
    await page.getByLabel("Metric").selectOption("power");
    await page.getByRole("img", { name: "Power" }).waitFor();
    await page.locator("summary").filter({ hasText: "View latest chart readings" }).click();
    await page.getByRole("table", { name: "View latest chart readings" }).getByText("15 W", { exact: true }).waitFor();
    await page.getByRole("button", { name: "Topology" }).click();
    await page.getByRole("button",{name:"Force layout",exact:true}).click();
    await page.locator(".force-map").waitFor();
    assert.equal(await page.locator('.force-node[data-kind="machine"]').count(), 2);
    await page.locator("#fleet-query").fill("offline");
    assert.equal(await page.locator('.force-node[data-kind="machine"]').count(), 1);
    await page.locator("#clear-filters").click();
    await page.getByRole("button",{name:"Mesh",exact:true}).click();
    await page.getByText("Failed", {exact:true}).waitFor();
    await page.getByRole("button",{name:"Power connections",exact:true}).click();
    assert.equal(await page.locator(".circuit").count(),2);
    await page.locator('[data-outlet="strip.1"]').click();
    await page.locator(".inspector").getByText("Unassigned", {exact:true}).waitFor();
    await page.locator(".inspector").getByText("Stale", {exact:true}).waitFor();
    await page.getByRole("button", { name: "worker-01 Reporting", exact: true }).click();
    for (const item of ["lee", "repo", "test-job", "Workspace lock"]) {
      await page.getByText(item, { exact: true }).last().waitFor();
    }
    assert.deepEqual(await page.getByLabel("CLI client").locator("option").allTextContents(), ["Select…", "codex"]);
    await page.getByLabel("CLI client").selectOption("codex");
    await page.getByLabel("Prompt", { exact: true }).fill("check output");
    await page.getByRole("button", { name: "Send prompt" }).click();
    await page.getByText("Accepted", { exact: true }).waitFor();
    assert.deepEqual(actions[0], { node: "worker-01", action: "prompt", client: "codex", prompt: "check output" });
    await page.getByRole("button", { name: "Terminate process 321" }).click();
    await Promise.all([
      page.waitForResponse(response => response.url().endsWith("/api/action")),
      page.getByRole("button", { name: "Confirm" }).click(),
    ]);
    assert.deepEqual(actions[1], { node: "worker-01", action: "kill", pid: 321 });
    await page.getByRole("link", { name: "Open page" }).waitFor();
    assert.equal(await page.getByRole("link", { name: "Open page" }).getAttribute("href"), "http://localhost:3000/");
    await page.getByLabel("Project", { exact: true }).selectOption("web");
    await Promise.all([
      page.waitForResponse(response => response.url().endsWith("/api/action")),
      page.getByRole("button", { name: "Start server" }).click(),
    ]);
    assert.deepEqual(actions[2], { node: "worker-01", action: "dev", project: "web" });
    for (const [label, expected] of [["Stop server", { action: "stop", pid: 456 }], ["Clear caches", { action: "clear" }]]) {
      await page.getByRole("button", { name: label }).click();
      await Promise.all([
        page.waitForResponse(response => response.url().endsWith("/api/action")),
        page.getByRole("button", { name: "Confirm" }).click(),
      ]);
      assert.deepEqual(actions.at(-1), { node: "worker-01", ...expected });
    }
    await page.getByLabel("Snapshot time").fill("2026-12-19T13:00");
    await page.getByRole("button", { name: "View snapshot" }).click();
    await page.getByText("Historical snapshot", { exact: true }).waitFor();
    assert.equal(snapshots[0], new Date("2026-12-19T13:00").valueOf());
    assert.equal(await page.getByRole("button", { name: "Send prompt" }).count(), 0);
    await page.getByRole("button", { name: "Return to live" }).click();
    await page.getByRole("button", { name: "Send prompt" }).waitFor();
    await page.getByLabel("Language").selectOption("de");
    await page.getByRole("button", { name: "Übersicht" }).waitFor();
    assert.equal(await page.locator("html").getAttribute("lang"), "de");
    await page.getByRole("button", { name: "Übersicht" }).click();
    assert.deepEqual(errors, []);
    await page.setViewportSize({ width: 390, height: 844 });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true);
    await capture("phone");
    reject = true;
    await page.getByRole("button", { name: "Aktualisieren" }).click();
    await page.getByText("Das Zugriffstoken wurde abgelehnt.", { exact: true }).waitFor();
    await page.getByLabel("Zugriffstoken").waitFor();
    console.log("Fleet browser contract passed");
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
