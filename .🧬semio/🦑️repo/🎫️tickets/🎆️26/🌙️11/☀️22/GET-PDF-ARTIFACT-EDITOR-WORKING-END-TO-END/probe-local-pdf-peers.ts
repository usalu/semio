/** 🔭️ Observes whether a local-only host can connect two independent PDF browser sessions. */
import { chromium, fixtures, out, session } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";

const browser = await chromium.launch();
const fixture = join(fixtures, "content.pdf");
const peers = '[data-peer-cursor],[data-peer-caret],[data-peer-actor]';
const marker = "Unshared local PDF probe";
const evidence: Record<string, unknown> = {};

try {
  const first = await session(browser, "en-US", "local-peer-a");
  const sockets = new Set<string>();
  first.page.on("websocket", socket => sockets.add(new URL(socket.url()).pathname));
  const firstOpen = await first.open(fixture);
  evidence.firstOpen = firstOpen;
  if (!firstOpen.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(firstOpen.notice);

  const second = await session(browser, "de-DE", "local-peer-b");
  second.page.on("websocket", socket => sockets.add(new URL(socket.url()).pathname));
  const secondOpen = await second.open(fixture);
  evidence.secondOpen = secondOpen;
  if (!secondOpen.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(secondOpen.notice);

  const canvas = first.page.locator(".semio-canvas-2d-host canvas").first();
  await canvas.hover({ timeout: 10_000 });
  await first.page.waitForTimeout(4000);
  evidence.peerMarksWhilePointerIsOverCanvas = await second.page.locator(peers).count();
  await first.page.mouse.move(0, 0);
  await first.page.waitForTimeout(1500);
  evidence.peerMarksAfterPointerLeavesCanvas = await second.page.locator(peers).count();

  evidence.insert = await first.insertText(marker);
  const ownRow = first.page.getByRole("button", { name: `Text: ${marker}`, exact: true });
  const ownVisible = await ownRow.waitFor({ state: "visible", timeout: 25_000 }).then(() => true, () => false);
  await second.page.waitForTimeout(4000);
  evidence.localEdit = { ownVisible, peerMatches: await second.page.getByRole("button", { name: `Text: ${marker}`, exact: true }).count() };
  evidence.sockets = [...sockets];
  evidence.status = [await first.alerts(), await second.alerts()];
  evidence.faults = [first.faults, second.faults];
} catch (error) {
  evidence.error = String(error);
  process.exitCode = 1;
} finally {
  await browser.close();
  await writeFile(join(out, "local-peers.json"), JSON.stringify(evidence, null, 2));
}
