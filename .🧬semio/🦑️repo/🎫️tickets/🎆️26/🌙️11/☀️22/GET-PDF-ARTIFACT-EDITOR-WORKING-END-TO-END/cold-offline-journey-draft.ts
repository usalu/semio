import type { Browser, BrowserContext, Page } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { chromium, out, session } from "./journey-kit.ts";
import { python } from "./command-python.ts";
import { assessColdOffline } from "./cold-offline-evidence.mjs";

type Witness = { controlled: boolean; state: string; generation: string; clientPin: string };
type DocumentWitness = { id: string; revision: string; archiveSha256: string; parentRevision?: string };
type Canary = { reached: boolean; noStore: boolean; origin: string; nonce: string; failure?: "connection-refused" | "internet-disconnected" };
type Services = {
  origin: string;
  verifySealedRelease(): Promise<{ generation: string; siteSha256: string }>;
  workerWitness(page: Page): Promise<Witness | null>;
  documentWitness(page: Page, previous?: DocumentWitness): Promise<DocumentWitness | null>;
  processStarted(context: BrowserContext, profile: string): Promise<{ incarnation: string; profile: string }>;
  processExited(incarnation: string): Promise<boolean>;
  hostCanary(nonce: string): Promise<Canary>;
  browserCanary(context: BrowserContext, nonce: string): Promise<Canary>;
  stopOwnedServer(): Promise<boolean>;
};

/** 🧊️ Draft for a future mounted release; caller must supply real owner, process and canary authorities. */
export async function coldOfflineJourney(services: Services) {
  const required = ["verifySealedRelease", "workerWitness", "documentWitness", "processStarted", "processExited", "hostCanary", "browserCanary", "stopOwnedServer"] as const;
  if (!services || required.some(name => typeof services[name] !== "function")) throw new Error("cold-offline authority preconditions missing");
  const url = new URL(services.origin);
  if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || url.pathname !== "/" || url.search || url.hash || url.username || url.password) throw new Error("cold-offline origin must be an owned loopback server");
  const generated = resolve(import.meta.dir, "🗑️generated"), location = relative(generated, out);
  if (!location || isAbsolute(location) || location === ".." || location.startsWith(".." + sep)) throw new Error("cold-offline evidence must be in a separate generated directory");
  const profile = join(out, "cold-profile"), source = join(out, "cold-offline.pdf"), script = join(import.meta.dir, "cold-offline-oracle.py");
  await mkdir(profile);
  const invoke = (...args: string[]) => { const result = Bun.spawnSync([...python, script, ...args], { stdout: "pipe", stderr: "pipe", timeout: 120_000 }); if (result.exitCode !== 0) throw new Error("cold-offline PDF oracle failed: " + result.stderr.toString().slice(-1000)); return result.stdout.toString().trim(); };
  const readerEvidence = (path: string, stage: string) => { const line = invoke("verify", path, stage).split("\n").find(value => value.startsWith('{"stage"')); if (!line) throw new Error("cold-offline reader evidence missing"); return JSON.parse(line); };
  const events: string[] = [], evidence: Record<string, any> = { events, network: { scope: "owned-loopback-origin", protocol: "cold-origin-canary/v1" }, process: {}, readers: {}, faults: 0, droppedEvidence: 0 };
  let online: Awaited<ReturnType<typeof session>> | undefined, cold: Awaited<ReturnType<typeof session>> | undefined, context: BrowserContext | undefined;
  try {
    invoke("fixture", source);
    evidence.seal = await services.verifySealedRelease();
    if (!/^[a-f0-9]{64}$/u.test(evidence.seal?.generation ?? "") || !/^[a-f0-9]{64}$/u.test(evidence.seal?.siteSha256 ?? "")) throw new Error("verified sealed generation is missing");
    events.push("seal-verified");
    context = await chromium.launchPersistentContext(profile, { locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 }, args: ["--in-process-gpu"] });
    const first = await services.processStarted(context, profile); evidence.process.first = first.incarnation; evidence.process.profile = first.profile; events.push("online-start");
    online = await session(null as unknown as Browser, "en-US", "cold-online", undefined, { context, url: services.origin, storageEvidence: false, consoleLimitBytes: 1_000_000 });
    const onlineNonce = crypto.randomUUID(), hostUp = await services.hostCanary(onlineNonce), browserUp = await services.browserCanary(context, onlineNonce);
    evidence.network.onlineHostCanary = hostUp.reached && hostUp.origin === services.origin && hostUp.nonce === onlineNonce;
    evidence.network.onlineBrowserCanary = browserUp.reached && browserUp.origin === services.origin && browserUp.nonce === onlineNonce;
    evidence.network.noStore = hostUp.noStore && browserUp.noStore; events.push("online-canary");
    if (!evidence.network.onlineHostCanary || !evidence.network.onlineBrowserCanary || !evidence.network.noStore) throw new Error("online canary control failed");
    evidence.onlineRelease = await services.workerWitness(online.page); events.push("online-release");
    if (!evidence.onlineRelease || evidence.onlineRelease.generation !== evidence.seal.generation || evidence.onlineRelease.clientPin !== evidence.seal.generation || evidence.onlineRelease.state !== "ready" || !evidence.onlineRelease.controlled) throw new Error("exact admitted release witness missing");
    const opened = await online.open(source);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("fixture open not confirmed");
    const firstEdit = await online.insertText("First durable edit", "1");
    if (!firstEdit.visible) throw new Error("online edit not visible");
    const firstSave = await online.save("cold-online.pdf", 180_000); evidence.onlineFilename = firstSave.suggested;
    evidence.readers.online = readerEvidence(firstSave.path, "online");
    evidence.before = await services.documentWitness(online.page);
    if (!evidence.before || !evidence.before.id || !evidence.before.revision || !/^[a-f0-9]{64}$/u.test(evidence.before.archiveSha256)) throw new Error("durable document witness missing");
    events.push("document-checkpoint");
    await online.context.close(); context = undefined;
    evidence.process.firstExited = await services.processExited(first.incarnation); events.push("online-browser-exited");
    if (!evidence.process.firstExited) throw new Error("online browser process did not exit");
    evidence.network.serverStopped = await services.stopOwnedServer(); events.push("server-stopped");
    const coldNonce = crypto.randomUUID(), hostDown = await services.hostCanary(coldNonce);
    evidence.network.nonceFresh = coldNonce !== onlineNonce;
    evidence.network.offlineHostRefused = !hostDown.reached && hostDown.failure === "connection-refused" && hostDown.origin === services.origin && hostDown.nonce === coldNonce;
    evidence.network.noStore = evidence.network.noStore && hostDown.noStore; events.push("host-canary-refused");
    if (!evidence.network.serverStopped || !evidence.network.offlineHostRefused) throw new Error("owned server still reachable");
    context = await chromium.launchPersistentContext(profile, { locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 }, args: ["--in-process-gpu"] });
    const second = await services.processStarted(context, profile); evidence.process.second = second.incarnation; evidence.process.sameProfile = second.profile === first.profile; events.push("cold-browser-start");
    if (!second.incarnation || second.incarnation === first.incarnation || !evidence.process.sameProfile) throw new Error("browser restart or profile identity not established");
    let earlyNavigation = false;
    const watch = (page: Page) => {
      const check = (value: string) => { try { if (new URL(value).origin === url.origin) earlyNavigation = true; } catch {} };
      check(page.url()); page.on("framenavigated", frame => { if (frame === page.mainFrame()) check(frame.url()); });
    };
    context.on("page", watch); for (const page of context.pages()) watch(page);
    await context.setOffline(true); events.push("context-offline");
    const browserDown = await services.browserCanary(context, coldNonce);
    evidence.network.offlineBrowserRefused = !browserDown.reached && ["connection-refused", "internet-disconnected"].includes(browserDown.failure ?? "") && browserDown.origin === services.origin && browserDown.nonce === coldNonce;
    evidence.network.noStore = evidence.network.noStore && browserDown.noStore;
    evidence.network.offlineBeforeNavigation = true; events.push("browser-canary-refused");
    if (!evidence.network.offlineBrowserRefused || earlyNavigation) throw new Error("relaunched browser canary failed or target navigated before offline gate");
    context.off("page", watch);
    cold = await session(null as unknown as Browser, "en-US", "cold-offline", undefined, { context, url: services.origin, storageEvidence: false, consoleLimitBytes: 1_000_000 });
    events.push("cold-navigation");
    evidence.offlineRelease = await services.workerWitness(cold.page); events.push("offline-release");
    if (!evidence.offlineRelease || evidence.offlineRelease.generation !== evidence.seal.generation || evidence.offlineRelease.clientPin !== evidence.seal.generation || evidence.offlineRelease.state !== "ready" || !evidence.offlineRelease.controlled) throw new Error("offline generation witness missing or wrong");
    if (await cold.page.locator("[data-semio-reopen-skipped]").count()) throw new Error("document reopen skipped");
    evidence.restored = await services.documentWitness(cold.page, evidence.before);
    if (!evidence.restored || evidence.restored.id !== evidence.before.id || evidence.restored.revision !== evidence.before.revision || evidence.restored.archiveSha256 !== evidence.before.archiveSha256 || !await cold.shows("First durable edit", 180_000)) throw new Error("durable document did not restore to the checkpoint");
    events.push("document-restored");
    const secondEdit = await cold.insertText("Second offline edit", "1");
    if (!secondEdit.visible) throw new Error("offline edit not visible"); events.push("offline-edit");
    const finalSave = await cold.save("cold-offline-result.pdf", 180_000); evidence.offlineFilename = finalSave.suggested;
    evidence.readers.offline = readerEvidence(finalSave.path, "offline");
    evidence.after = await services.documentWitness(cold.page, evidence.before); events.push("offline-save");
    await cold.context.close(); context = undefined;
    evidence.process.secondExited = await services.processExited(second.incarnation); events.push("offline-browser-exited");
  } catch (error) { evidence.error = String(error).slice(0, 1000); }
  finally {
    if (context) await context.close().catch(error => { evidence.closeError = String(error).slice(0, 500); });
    for (const pane of [online, cold]) if (pane) { const stats = pane.consoleStats(); evidence.faults += pane.faults.length; evidence.droppedEvidence += stats.dropped + stats.faultsDropped; }
    evidence.verdict = assessColdOffline(evidence);
    await writeFile(join(out, "cold-offline-journey.json"), JSON.stringify(evidence, null, 2) + "\n");
  }
  return evidence;
}
