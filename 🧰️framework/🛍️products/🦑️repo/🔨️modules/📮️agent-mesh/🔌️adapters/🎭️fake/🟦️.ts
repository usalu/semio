import { randomUUID } from "node:crypto";
import { writeSync } from "node:fs";
import { text } from "node:stream/consumers";

const emit = (event: Record<string, unknown>): void => void writeSync(1, `${JSON.stringify(event)}\n`);
const stop = (code: string, message: string, untilMs: number | null = null): never => {
  emit({ type: "failure", code, untilMs, text: message });
  process.exit(1);
};

const resume = process.argv.indexOf("--resume");
emit({ type: "session", sessionId: resume < 0 ? randomUUID() : process.argv[resume + 1] });
const said: string[] = [];
for (const line of (await text(process.stdin)).split(/\r?\n/)) {
  const [, directive, value = ""] = /^(\S+)(?: (.*))?$/.exec(line) ?? [];
  if (directive === "say") said.push(value);
  else if (directive === "chain") said.push(process.env.SEMIO_AGENT_CHAIN ?? "");
  else if (directive === "sleep") {
    emit({ type: "progress", note: "sleep" });
    await new Promise((done) => setTimeout(done, Number(value)));
  } else if (directive === "need") emit({ type: "permission", tool: value });
  else if (directive === "limit") stop("usage-limit", "fake usage limit", Number(value));
  else if (directive === "logout") stop("not-signed-in", "fake is not signed in");
  else if (directive === "fail") stop("client-error", "fake failed");
  else if (directive === "hang") await new Promise(() => setInterval(() => {}, 1000));
}
emit({ type: "result", ok: true, text: said.join("\n") });
