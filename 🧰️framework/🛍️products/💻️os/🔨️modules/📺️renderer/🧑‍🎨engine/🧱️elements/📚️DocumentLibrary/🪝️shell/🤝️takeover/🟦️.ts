import type { BrowserTabV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";

export async function takeOverSelectedDocumentV1(ports: Readonly<{ current(): string | null; tab(): Promise<BrowserTabV1>; releaseUnused(tab: BrowserTabV1, id: string, epoch: number): Promise<void>; reopen(id: string, current: () => boolean): Promise<boolean>; busy(): void; failed(error: unknown): void }>): Promise<void> {
  const id = ports.current();
  if (id === null) return;
  let acquired: Readonly<{ tab: BrowserTabV1; epoch: number }> | undefined;
  const release = async () => { const claim = acquired; acquired = undefined; if (claim) await ports.releaseUnused(claim.tab, id, claim.epoch); };
  try {
    const tab = await ports.tab();
    if (ports.current() !== id) return;
    const result = await tab.takeOver(id);
    if (result.role === "editor") acquired = { tab, epoch: result.epoch };
    if (ports.current() !== id) { await release(); return; }
    if (result.role === "editor") {
      if (!await ports.reopen(id, () => ports.current() === id)) await release();
    } else ports.busy();
  } catch (error) {
    const hadClaim = acquired !== undefined;
    try { await release(); } catch (cleanup) { ports.failed(cleanup); }
    if (!hadClaim && ports.current() === id) ports.busy();
    ports.failed(error);
  }
}
