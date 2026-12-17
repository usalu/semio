/** 🔎️ Separates SVG size admission from repeat-import behavior on an exact served component. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, stat, writeFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [origin, locale, attempt, only] = process.argv.slice(2);
const root = process.cwd();
const tests = resolve(root, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(tests, "🟦️.mjs"));
const { repoCacheDirectory } = require(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(root, "tools", "ms-playwright");
const { chromium } = require("playwright") as typeof import("playwright");
const { openCommandForm, openCommandRow } = await import(pathToFileURL(join(tests, "🎛️commands.mjs")).href);
const { waitImportedSvgTree } = await import(pathToFileURL(join(tests, "🌳️imported-svg.mjs")).href);
const { editWorkload } = await import(pathToFileURL(join(tests, "🕹️edit-fixture.mjs")).href);
const journey = await Bun.file(join(tests,"🔣️.json")).json();
const fixture = await Bun.file(join(tests,"🕹️edit.json")).json();
assert(journey.locales.includes(locale));
const target = new URL(origin);
target.searchParams.set("plugin", "draw");
const output = join(import.meta.dir, "🗑️generated", "performance-dec10", `ingress-${attempt}-${locale}`);
await mkdir(output);
const browser = await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const report: {scenario: string; failure: string | null; [key: string]: unknown}[] = [];
const persist = () => writeFile(join(output, "intake.json"), JSON.stringify(report, null, 2));
const mixedGrid = (columns: number, rows: number) => {
    const width = columns * 24, height = rows * 24;
    const shapes = Array.from({length: columns * rows}, (_, index) => {
        const x = index % columns * 24, y = Math.floor(index / columns) * 24;
        if (index % 3 === 0) return `<rect x="${x+3}" y="${y+3}" width="18" height="18" rx="3" fill="#0c4aa4"/>`;
        if (index % 3 === 1) return `<ellipse cx="${x+12}" cy="${y+12}" rx="9" ry="7" fill="#0c4aa4"/>`;
        return `<path d="M${x+3} ${y+19}Q${x+10} ${y+1} ${x+21} ${y+19}Z" fill="#0c4aa4"/>`;
    });
    return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${shapes.join("")}</svg>`;
};
const abort = () => void browser.close();
process.once("SIGTERM", abort);
try {
    const cases = attempt.startsWith("matrix") ? [
        ["mixed-first", [192]],
        ["mixed-window", [768]],
        ["mixed-repeat", [48, 192]],
        ["mixed-attached", [48, 192]],
        ["mixed-attached-export", [48, 192]],
        ["mixed-attached-reload", [48]],
    ] as const : attempt.startsWith("follow") ? [
        ["repeat-large", [48, 192]],
        ["after-export", [48, 192]],
        ["first-large", [768]],
    ] as const : [["first-large", [192]], ["repeat", [48, 24]]] as const;
    for (const [scenario, counts] of cases) {
        if (only && only !== scenario) continue;
        const context = await browser.newContext({locale, viewport:{width:1600,height:1000},acceptDownloads:true});
        await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
        const page = await context.newPage();
        const custody = {};
        if (process.env.DRAW_REPEAT_TRACE === "1" && scenario === "mixed-attached-export") {
            const { observeRepeatImport } = await import("./svg-repeat-browser-probe.mjs");
            await observeRepeatImport(page, custody);
        }
        const logs: {type:string;text:string}[] = [];
        let runtimeFault: string | null = null;
        page.on("worker", worker => worker.on("console", event => { const text = event.text().slice(0,16000); if (logs.length < 1000 && /replacement wait count|document load stalled|worker admission|guest fault/i.test(text)) logs.push({type:`worker-${event.type()}`,text}); }));
        await page.routeWebSocket(address => address.host === target.host && address.searchParams.has("token"), () => undefined);
        page.on("pageerror", error => { const text=String(error).slice(0,320); runtimeFault ??= text; if(logs.length<240)logs.push({type:"pageerror",text}); });
        page.on("console", event => {
            const text = event.text().slice(0,16000);
            if (/retained surface render fault|guest fault|worker rejection|refused: dispatch-failed/i.test(text)) runtimeFault ??= text;
            if (logs.length < 1000 && (["warning","error"].includes(event.type()) || /replacement wait count|document load stalled|worker admission|dispatch-failed/i.test(text))) logs.push({type:event.type(),text});
        });
        await page.addInitScript(() => {
            const trace: unknown[] = [];
            Object.assign(window, {drawImportProbe: trace});
            document.addEventListener("change", event => {
                if (event.target instanceof HTMLInputElement && event.target.files) trace.push({files:[...event.target.files].map(({name,size,type})=>({name,size,type}))});
            }, true);
            new PerformanceObserver(entries => {
                for (const {name, duration, detail} of entries.getEntries() as PerformanceMeasure[]) if (name.startsWith("semio.") && trace.length < 1000) trace.push({name,duration,detail});
            }).observe({entryTypes:["measure"]});
        });
        let attachedEvents: { path: string; initialBytes: number } | undefined;
        try {
            await page.goto(target.href,{waitUntil:"domcontentloaded",timeout:60000});
            await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});
            assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),journey.ready);
            if (scenario.includes("attached")) {
                const folder = join(output, scenario === "mixed-attached" ? "a" : scenario === "mixed-attached-export" ? "b" : "c");
                assert(join(folder, ".semio", "canonical-bootstrap.db").length <= 256);
                await mkdir(folder);
                await page.locator('[id="s-sync-status"]').first().click({timeout:15000});
                const utility = page.locator('[id="framework.sync.folder"]').first();
                if (!await utility.isVisible()) await page.locator('[id="ui.utilities.group.sync"]').first().click({timeout:15000});
                await utility.click({timeout:15000});
                const path = page.locator('[id="framework.sync.folder.path"]');
                await path.fill(folder,{timeout:15000});
                await page.getByRole("button",{name:/^(attach|verbinden)$/i}).click({timeout:15000});
                await path.waitFor({state:"hidden",timeout:15000});
                await utility.click({timeout:15000});
                await page.getByRole("button",{name:/^(detach|trennen)$/i}).waitFor({state:"visible",timeout:15000});
                const panel = page.locator('[data-slot="panel"][id="framework.panelTab.s-sync-status"]').first();
                await page.keyboard.press("Escape");
                if (!await panel.waitFor({state:"hidden",timeout:2000}).then(() => true, () => false)) {
                    await page.locator('[id="s-sync-status"]').first().click({timeout:15000});
                    await panel.waitFor({state:"hidden",timeout:15000});
                }
                const events = join(folder, ".semio", "events.semio");
                const until = Date.now() + 30000;
                while (!(await stat(events).catch(() => undefined))?.size) {
                    if (Date.now() >= until) throw Error("Attached folder did not write its initial event log");
                    await delay(100);
                }
                attachedEvents = { path: events, initialBytes: (await stat(events)).size };
                report.push({scenario, failure:null, attachmentBytes:attachedEvents.initialBytes});
                await persist();
            }
            for (const count of counts) {
                const dimensions = fixture.counts.find((size: {columns:number;rows:number}) => size.columns * size.rows === count) ?? {columns:6,rows:4};
                const workload = editWorkload(dimensions, fixture.spacing);
                assert.equal(workload.count,count);
                const command = await openCommandRow(page,{...journey.exportCommand,command:"importSvg"});
                const [chooser] = await Promise.all([page.waitForEvent("filechooser",{timeout:30000}),command.click({timeout:15000})]);
                await page.evaluate(() => { (window as unknown as {drawImportProbe:unknown[]}).drawImportProbe.length = 0; });
                logs.length = 0;
                const started = performance.now();
                const buffer = Buffer.from(scenario.startsWith("mixed-") ? mixedGrid(dimensions.columns, dimensions.rows) : workload.svg);
                await chooser.setFiles({name:`probe-${scenario}-${count}.svg`,mimeType:"image/svg+xml",buffer});
                const treeFailure = await waitImportedSvgTree(page,count,50000).then(()=>null, (error: Error) => String(error));
                const elapsedMs = Math.round(performance.now()-started);
                if (!treeFailure) await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
                let windowFailure: string | null = null;
                if (!treeFailure && scenario === "mixed-window") {
                    const window = page.locator('[data-tree-window-key="svg"]').first();
                    const row = (index: number) => window.locator('[role="treeitem"][aria-level="2"][aria-posinset="' + index + '"][aria-setsize="' + count + '"]');
                    try {
                        await row(1).waitFor({state:"visible",timeout:10000});
                        const scroll = (edge: "first" | "last") => window.evaluate((element, edge) => {
                            for (let parent = element.parentElement; parent; parent = parent.parentElement) {
                                if (parent.scrollHeight - parent.clientHeight < 2) continue;
                                if (!/^(auto|scroll|overlay)$/u.test(getComputedStyle(parent).overflowY)) continue;
                                parent.scrollTop = edge === "first" ? 0 : parent.scrollHeight;
                                return parent.scrollTop;
                            }
                            throw Error("Layers tree has no scrollable viewport");
                        }, edge);
                        assert(await scroll("last") > 0);
                        await row(count).waitFor({state:"visible",timeout:15000});
                        assert(await window.locator('[role="treeitem"]').count() < count);
                        assert.equal(await scroll("first"),0);
                        await row(1).waitFor({state:"visible",timeout:15000});
                    } catch (error) {
                        windowFailure = String(error);
                    }
                }
                const failure = treeFailure ?? windowFailure ?? runtimeFault;
                const surface = await page.evaluate(() => {
                    const panel = document.getElementById("framework.panelTab.framework.panel.artifact");
                    const rows = panel?.querySelectorAll('[role="treeitem"]');
                    const windows = panel?.querySelectorAll('[data-tree-window-key]');
                    return {
                        logicalCount: document.querySelector('[data-tree-window-key="svg"]')?.getAttribute("data-tree-window-total"),
                        panelRoster: {
                            rowCount: rows?.length ?? 0,
                            rows: Array.from(rows ?? []).slice(0, 128).map(row => ({
                                id: row.id,
                                level: row.getAttribute("aria-level"),
                                position: row.getAttribute("aria-posinset"),
                                setSize: row.getAttribute("aria-setsize"),
                                expanded: row.getAttribute("aria-expanded"),
                            })),
                            windows: Array.from(windows ?? []).slice(0, 16).map(window => Object.fromEntries(
                                window.getAttributeNames().filter(name => /^data-tree-window-/u.test(name)).map(name => [name, window.getAttribute(name)]),
                            )),
                        },
                        messages: [...document.querySelectorAll('[data-notice-code], [role="alert"], [role="progressbar"]')].map(node=>({code:node.getAttribute("data-notice-code"),text:node.textContent?.trim()})),
                        trace: (window as unknown as {drawImportProbe:unknown[]}).drawImportProbe,
                    };
                });
                const entry = {scenario,count,bytes:buffer.byteLength,elapsedMs,failure,treeFailure,windowFailure,runtimeFault,logs:[...logs],...surface,...structuredClone(custody)};
                report.push(entry);
                console.log(JSON.stringify({scenario,count,bytes:entry.bytes,elapsedMs:entry.elapsedMs,failure,logicalCount:surface.logicalCount,messages:surface.messages}));
                await persist();
                if (failure) await page.screenshot({path:join(output,`${scenario}-${count}.png`)}).catch(()=>undefined);
                if (!treeFailure && (scenario === "after-export" || scenario === "mixed-attached-export") && count === 48) {
                    const form = await openCommandForm(page,journey.exportCommand);
                    await form.arg("format").click({timeout:15000});
                    await page.getByRole("option",{name:"PDF",exact:true}).click({timeout:15000});
                    const [download] = await Promise.all([page.waitForEvent("download",{timeout:120000}),form.execute.click({timeout:15000})]);
                    assert.equal(await download.failure(),null);
                    console.log(JSON.stringify({scenario,exported:download.suggestedFilename()}));
                }
            }
            if (scenario === "mixed-attached-reload" && !report.some(row => row.scenario === scenario && row.treeFailure)) {
                assert(attachedEvents, "Reload requires the attached event log");
                const deadline = Date.now() + 60000;
                let size = (await stat(attachedEvents.path)).size;
                while (size <= attachedEvents.initialBytes && Date.now() < deadline) {
                    await delay(100);
                    size = (await stat(attachedEvents.path)).size;
                }
                assert(size > attachedEvents.initialBytes, `Imported SVG did not append to the attached event log (${size} bytes)`);
                report.push({scenario, failure:null, persistedBytes:size, attachmentBytes:attachedEvents.initialBytes});
                await persist();
                const utility = page.locator('[id="framework.sync.folder"]').first();
                const panel = page.locator('[data-slot="panel"][id="framework.panelTab.s-sync-status"]').first();
                if (!await panel.isVisible()) await page.locator('[id="s-sync-status"]').first().click({timeout:15000});
                if (!await utility.isVisible()) await page.locator('[id="ui.utilities.group.sync"]').first().click({timeout:15000});
                await utility.click({timeout:15000});
                await page.waitForFunction(() => [...document.querySelectorAll('[data-semio-sync-status]')].some(element => /(?:^|·)\s*(?:saved|gespeichert)(?:\s*·|$)/i.test(element.textContent ?? "")), undefined, {timeout:60000});
                const start = performance.now();
                await page.reload({waitUntil:"domcontentloaded",timeout:60000});
                await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});
                assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),journey.ready);
                await page.locator(`[id="${journey.persistence.reconnect}"]`).first().click({timeout:15000});
                await waitImportedSvgTree(page,counts[0],60000);
                report.push({scenario,failure:null,restoredLayers:counts[0],reloadMs:Math.round(performance.now()-start)});
                await persist();
            }
        } catch (error) {
            const failure = String(error);
            report.push({scenario,failure,logs:[...logs]});
            console.error(JSON.stringify({scenario,failure}));
            await persist();
            await page.screenshot({path:join(output,`${scenario}-fault.png`)}).catch(()=>undefined);
        } finally {
            if (runtimeFault && !report.some(row => row.scenario === scenario && row.failure)) report.push({scenario,failure:runtimeFault,logs:[...logs]});
            await context.close();
        }
    }
} finally {
    await persist();
    if (attempt.startsWith("matrix") && (report.length === 0 || report.some(row => row.failure))) process.exitCode = 1;
    process.off("SIGTERM",abort);
    await browser.close();
}
