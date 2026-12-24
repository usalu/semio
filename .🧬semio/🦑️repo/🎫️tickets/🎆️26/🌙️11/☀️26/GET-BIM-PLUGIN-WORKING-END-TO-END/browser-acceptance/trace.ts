/** 🔬️ Records what every thread of the page does during one run and tells where the time goes, per thread: busy time, own time per function, time below each function. */
import { writeFile } from "node:fs/promises";

type Frame = { functionName: string; url?: string; codeType: string };
type Node = { id: number; parent?: number; callFrame: Frame };

export async function trace(browser: any, path: string, run: () => Promise<void>): Promise<string> {
  const cdp = await browser.newBrowserCDPSession();
  const complete = new Promise<{ stream?: string }>((done) => cdp.once("Tracing.tracingComplete", done));
  await cdp.send("Tracing.start", { categories: `disabled-by-default-v8.cpu_profiler,${process.env.TRACE_COARSE === "1" ? "" : "disabled-by-default-v8.cpu_profiler.hires,"}blink.user_timing,__metadata`, transferMode: "ReturnAsStream", streamFormat: "json" });
  const started = Date.now();
  await run();
  const took = Date.now() - started;
  await cdp.send("Tracing.end");
  const { stream } = await complete;
  const chunks: string[] = [];
  for (;;) {
    const read = await cdp.send("IO.read", { handle: stream, size: 4 << 20 });
    chunks.push(read.base64Encoded ? Buffer.from(read.data, "base64").toString("utf8") : read.data);
    if (read.eof) break;
  }
  await cdp.send("IO.close", { handle: stream });
  await cdp.detach();
  const text = chunks.join("");
  await writeFile(path, text);
  return `${took} ms\n${summary(JSON.parse(text).traceEvents)}`;
}

export function summary(events: any[], rows = 40): string {
  const names = new Map(events.filter((event) => event.name === "thread_name").map((event) => [`${event.pid}:${event.tid}`, event.args.name]));
  const threads = Map.groupBy(events.filter((event) => event.name === "ProfileChunk"), (event: any) => `${event.pid}:${event.id}`);
  const parts: { busy: number; text: string }[] = [];
  for (const chunks of threads.values()) {
    const nodes = new Map<number, Node>(chunks.flatMap((chunk: any) => chunk.args.data?.cpuProfile?.nodes ?? []).map((node: Node) => [node.id, node]));
    const own = new Map<string, number>(), below = new Map<string, number>();
    let busy = 0;
    for (const chunk of chunks) (chunk.args.data?.cpuProfile?.samples ?? []).forEach((id: number, index: number) => {
      const ms = (chunk.args.data.timeDeltas?.[index] ?? 0) / 1000;
      const stack: string[] = [];
      for (let node = nodes.get(id); node; node = node.parent === undefined ? undefined : nodes.get(node.parent)) stack.push(node.callFrame.functionName || `(anonymous ${(node.callFrame.url ?? "").split("/").slice(-2).join("/")})`);
      if (!stack.length || stack[0] === "(idle)" || stack[0] === "(root)") return;
      busy += ms;
      own.set(stack[0]!, (own.get(stack[0]!) ?? 0) + ms);
      for (const name of new Set(stack)) below.set(name, (below.get(name) ?? 0) + ms);
    });
    const list = (times: Map<string, number>) => [...times].sort((left, right) => right[1] - left[1]).slice(0, rows).map(([name, ms]) => `  ${ms.toFixed(1).padStart(8)} ${name.slice(0, 200)}`).join("\n");
    parts.push({ busy, text: `== ${names.get(`${chunks[0].pid}:${chunks[0].tid}`)} busy ${busy.toFixed(0)} ms\n own\n${list(own)}\n below\n${list(below)}` });
  }
  return parts.sort((left, right) => right.busy - left.busy).filter((part) => part.busy > 5).map((part) => part.text).join("\n");
}
