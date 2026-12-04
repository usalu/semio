import { existsSync, writeFileSync } from "node:fs";


async function lines(handle: (line: string) => boolean | void): Promise<void> {
  for await (const line of console) if (handle(line) === true) return;
}
/** 🏃️ Program of the sibling router: the former top-level body of its `📜️script.ts`, kept verbatim. */
export async function runScriptProgram(): Promise<void> {
  /** 🧭️ Behaviours of the journey fixture workspace: each mode is one task the dashboard journeys start. */
  const [mode = "", ...rest] = process.argv.slice(2);
  const mark = process.env.JOURNEY_MARK ?? "unset";
  const out = (text: string): void => { process.stdout.write(`${text}\n`); };
  
  if (mode === "words") {
    out("WORDS-READY type words, `quit` ends");
    await lines((line) => { out(`ECHO:${line}`); return line === "quit"; });
    out("WORDS-BYE");
  } else if (mode === "test-file-argv") {
    out(`TEST-FILE-ARGV ${JSON.stringify(rest)}`);
    const origin = process.env.JOURNEY_TEST_WORKER;
    const named = rest[0] === "fleet" && rest[1] === "run" && rest[2] === `--on=${origin}` && rest[3] === "test-file" && rest[4] === "--";
    if (origin && (rest[1] === "--remote-only" || named)) {
      process.once("SIGINT", () => {
        writeFileSync(1, `[${origin}] FLEET-TEST-STOPPED\n`);
        process.exit(130);
      });
      out(`[${origin}] FLEET-TEST-ACCEPTED`);
      await lines(() => false);
    }
  } else if (mode === "receipt") {
    let input = "";
    process.once("SIGINT", () => {
      writeFileSync(1, `CANCEL-RECEIPT ${input}\n`);
      process.exit(Number(rest[0]));
    });
    out("RECEIPT-READY");
    await lines((line) => { input = line; out(`RECEIPT-INPUT ${input}`); });
  } else if (mode === "serve") {
    const port = Number(process.env.JOURNEY_PORT);
    const server = Bun.serve({ port, hostname: "127.0.0.1", fetch: async (request) => { if (process.env.JOURNEY_HTTP_DELAY) await Bun.sleep(Number(process.env.JOURNEY_HTTP_DELAY)); return process.env.JOURNEY_HTTP_GATE && !existsSync(process.env.JOURNEY_HTTP_GATE) ? new Response("warming", { status: 503 }) : new Response(`journey-ok ${mark} ${new URL(request.url).pathname}`); } });
    out(`journey server listening on http://127.0.0.1:${server.port}`);
    await new Promise(() => {});
  } else if (mode === "ticker") {
    out(`TICKER-START pid=${process.pid} mark=${mark}`);
    for (let tick = 1; ; tick++) { await Bun.sleep(300); out(`TICK ${tick} pid=${process.pid} mark=${mark}`); }
  } else if (mode === "noisy-output") {
    const stop = () => { writeFileSync("noise-stop", "NOISY-STOPPED\n"); process.exit(130); };
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    out("NOISY-READY");
    while (!existsSync("start-noise")) await Bun.sleep(2);
    const frame = (`\u001b[38;5;160m${"0123456789abcdef".repeat(12)}\u001b[0m\n`).repeat(1024);
    writeFileSync("noise-started", "");
    const until = performance.now() + 6000;
    while (performance.now() < until) {
      await new Promise<void>((resolve, reject) => process.stdout.write(frame, error => error ? reject(error) : resolve()));
      await Bun.sleep(1);
    }
  } else if (mode === "burst") {
    const bytes = Number(rest[0] ?? process.env.JOURNEY_BURST_BYTES ?? "1048576");
    const line = `${"0123456789abcdef".repeat(4)}\n`;
    const block = line.repeat(1024);
    let written = 0;
    while (written < bytes) { process.stdout.write(block); written += block.length; }
    out(`BURST-DONE ${written}`);
  } else if (mode === "exit") {
    out(`EXITING with ${rest[0] ?? "3"}`);
    process.exit(Number(rest[0] ?? "3"));
  } else if (mode === "env") {
    out(`ENV mark=${mark} cwd=${process.cwd().length > 0} lang=${process.env.SEMIO_LANGUAGE ?? "unset"}`);
  } else if (mode === "configured") {
    out(`CONFIGURED ${JSON.stringify({ message: mark, flavor: process.env.JOURNEY_FLAVOR ?? "unset", enabled: process.env.JOURNEY_ENABLED === "yes", args: rest, extra: process.env.JOURNEY_EXTRA ?? "unset" })}`);
  } else if (mode === "open-url") {
    const delay = Number(process.env.JOURNEY_OPEN_DELAY ?? "0");
    writeFileSync(process.env.JOURNEY_OPEN_RECORD!, JSON.stringify({ url: rest[0], ...(delay > 0 ? { pid: process.pid } : {}) }));
    if (delay > 0) await Bun.sleep(delay);
  } else if (mode === "terminal") {
    const { parseDeveloperArguments, planDeveloperRequest } = await import("../../../../../💻️client/🛠️developer-tools/🟦️.ts");
    const { developerMessageV1 } = await import("../../../../../💻️client/🛠️developer-tools/🏃️process/🟦️.ts");
    const root = process.cwd();
    const request = parseDeveloperArguments(["terminal", ...rest]);
    writeFileSync(process.env.JOURNEY_TERMINAL_RECORD!, JSON.stringify({ args: rest, root }));
    out(`[developer-tools] ${developerMessageV1("running")}: terminal`);
    const plan = await planDeveloperRequest(root, request, process.platform, process.env);
    const shell = Bun.spawn([plan.command, ...plan.args], { cwd: plan.cwd, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    process.exit(await shell.exited);
  } else if (mode === "probe") {
    const response = await fetch(rest[0]!);
    out(`PROBE ${response.status} ${await response.text()}`);
    process.exit(response.ok ? 0 : 1);
  } else if (mode === "title") {
    process.stdout.write(`\u001b]0;journey-title-${mark}\u0007`);
    out("TITLE-SET");
    await Bun.sleep(3000);
  } else if (mode === "resize") {
    const measure = (): string => {
      const probe = process.platform === "win32" ? Bun.spawnSync(["cmd", "/c", "mode con"], { stdin: "inherit", stdout: "pipe", stderr: "ignore" }) : Bun.spawnSync(["stty", "size"], { stdin: "inherit", stdout: "pipe", stderr: "ignore" });
      const text = probe.stdout.toString();
      if (process.platform === "win32") return `SIZE ${/Columns:\s*(\d+)/.exec(text)?.[1]}x${/Lines:\s*(\d+)/.exec(text)?.[1]}`;
      const [rows, columns] = text.trim().split(/\s+/);
      return `SIZE ${columns}x${rows}`;
    };
    let shown = "";
    for (;;) {
      const size = measure();
      if (size !== shown) { out(size); shown = size; }
      await Bun.sleep(250);
    }
  } else {
    out(`unknown mode ${mode}`);
    process.exit(2);
  }
}
