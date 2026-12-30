/** ⏱️ Records bounded Chromium WebAssembly events across the editor's page and workers. */
import type { Browser } from "playwright";

type Event = {
  name?: string;
  cat?: string;
  ph?: string;
  ts?: number;
  dur?: number;
  pid?: number;
  tid?: number;
};

const startMark = "lowpoly-boot-document";
const drawMark = "lowpoly-boot-drawn";
const capacity = 256;

export async function beginBootWasmTrace(browser: Browser) {
  const session = await browser.newBrowserCDPSession();
  const sampled: Event[] = [];
  let observed = 0;
  let origin: number | undefined;
  let draw: number | undefined;
  session.on("Tracing.dataCollected", (batch: { value: Event[] }) => {
    for (const event of batch.value) {
      if (event.ts === undefined) continue;
      if (event.name === startMark) origin = origin === undefined ? event.ts : Math.min(origin, event.ts);
      if (event.name === drawMark) draw = event.ts;
      if (!/wasm/i.test(event.cat ?? "") && !/wasm/i.test(event.name ?? "")) continue;
      observed++;
      if (sampled.length < capacity) {
        sampled.push(event);
        continue;
      }
      const duration = event.dur ?? 0;
      const shortest = sampled.reduce((min, entry, i) => (entry.dur ?? 0) < (sampled[min]?.dur ?? 0) ? i : min, 0);
      if (duration > (sampled[shortest]?.dur ?? 0)) sampled[shortest] = event;
    }
  });
  try {
    await session.send("Tracing.start", {
      categories: "blink.user_timing,v8.wasm,disabled-by-default-v8.wasm",
      options: "record-until-full",
    });
  } catch (error) {
    await session.detach();
    throw error;
  }
  return {
    startMark, drawMark,
    finish: async () => {
      let timeout: ReturnType<typeof setTimeout> | undefined;
      try {
        const complete = new Promise<boolean>(resolve => {
          session.once("Tracing.tracingComplete", () => resolve(true));
          timeout = setTimeout(() => resolve(false), 10_000);
        });
        await session.send("Tracing.end");
        const completed = await complete;
        const zero = origin ?? Math.min(...sampled.map(event => event.ts!));
        return {
          completed, observed,
          origin: origin === undefined ? "first sampled WebAssembly event" : startMark,
          firstDrawMs: draw === undefined || !Number.isFinite(zero) ? null : (draw - zero) / 1000,
          events: sampled.sort((a, b) => a.ts! - b.ts!).map(event => ({
            name: event.name, phase: event.ph, startMs: (event.ts! - zero) / 1000,
            durationMs: event.dur === undefined ? null : event.dur / 1000,
            process: event.pid, thread: event.tid,
          })),
        };
      } finally {
        clearTimeout(timeout);
        await session.detach();
      }
    },
  };
}
