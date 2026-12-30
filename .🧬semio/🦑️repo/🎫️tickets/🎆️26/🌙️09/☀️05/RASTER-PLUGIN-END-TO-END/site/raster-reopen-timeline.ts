import { once } from "node:events";
import { mkdir, writeFile } from "node:fs/promises";
import type { Page } from "playwright";

/** ⏱️ Records a bounded Chromium CPU trace around one archive reload. */
export async function traceRasterReopenV1<T>(page: Page, restore: () => Promise<T>): Promise<T> {
  const mode = process.env.RASTER_REOPEN_CPU_TRACE;
  if (mode === "main") return profileRasterMainThreadV1(page, restore);
  if (mode !== "1") return restore();
  const browser = page.context().browser();
  if (browser?.browserType().name() !== "chromium") throw new Error("Raster reopen CPU tracing needs Chromium");
  const session = await browser.newBrowserCDPSession();
  try {
    await session.send("Tracing.start", {
      transferMode: "ReturnAsStream",
      traceConfig: { recordMode: "recordUntilFull", includedCategories: ["disabled-by-default-v8.cpu_profiler", "blink.user_timing"] },
    });
    let restored = false;
    try {
      const result = await restore();
      restored = true;
      return result;
    } finally {
      if (!restored) await session.send("Tracing.end").catch(() => undefined);
      else {
        const completed = once(session, "Tracing.tracingComplete", { signal: AbortSignal.timeout(10_000) }) as Promise<[{ stream?: string; dataLossOccurred?: boolean }]>;
        const [[{ stream, dataLossOccurred }]] = await Promise.all([completed, session.send("Tracing.end")]);
        if (!stream || dataLossOccurred) throw new Error("Chromium returned an incomplete Raster reopen CPU trace");
        const destination = new URL(`../🗑️generated/raster-reopen-cpu-${process.pid}.json`, import.meta.url);
        await mkdir(new URL("./", destination), { recursive: true });
        const writer = Bun.file(destination).writer();
        try {
          for (;;) {
            const chunk = await session.send("IO.read", { handle: stream, size: 256_000 });
            writer.write(chunk.base64Encoded ? Buffer.from(chunk.data, "base64") : chunk.data);
            if (chunk.eof) break;
            await writer.flush();
          }
        } finally {
          await writer.end();
          await session.send("IO.close", { handle: stream });
        }
        console.log("Raster reopen CPU trace", destination.pathname);
      }
    }
  } finally {
    await session.detach().catch(() => undefined);
  }
}

/** 🧭️ Samples only the editor's main thread when the full trace is too expensive. */
async function profileRasterMainThreadV1<T>(page: Page, restore: () => Promise<T>): Promise<T> {
  const session = await page.context().newCDPSession(page);
  try {
    await session.send("Profiler.enable");
    await session.send("Profiler.setSamplingInterval", { interval: 1000 });
    await session.send("Profiler.start");
    const result = await restore();
    const { profile } = await session.send("Profiler.stop");
    const destination = new URL(`../🗑️generated/raster-reopen-main-${process.pid}.cpuprofile`, import.meta.url);
    await mkdir(new URL("./", destination), { recursive: true });
    await writeFile(destination, JSON.stringify(profile));
    console.log("Raster reopen main profile", destination.pathname);
    return result;
  } finally {
    await session.detach().catch(() => undefined);
  }
}
