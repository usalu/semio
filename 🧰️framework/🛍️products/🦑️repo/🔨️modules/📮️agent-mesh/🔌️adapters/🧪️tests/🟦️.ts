import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { agentAdapterV1, type AgentClientV1, type AgentSignalV1, type AgentStartInputV1 } from "../🟦️.ts";

process.env.TZ = "UTC";
const fixtures = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const FAKE = fileURLToPath(new URL("../🎭️fake/🟦️.ts", import.meta.url));
const input = (task: string, extra: Partial<AgentStartInputV1> = {}): AgentStartInputV1 => ({ task, mode: "read", cwd: import.meta.dir, resume: null, maxTurns: null, seconds: 60, ...extra });

const read = (client: AgentClientV1, lines: [("stdout" | "stderr"), string][], exit: number | null): AgentSignalV1[] => {
  const reader = agentAdapterV1(client, () => fixtures.now).reader();
  return [...lines.flatMap(([stream, line]) => reader.line(stream, line)), ...reader.end(exit)];
};

const run = (task: string, env: Record<string, string> = {}, timeout = 20_000) => {
  const adapter = agentAdapterV1("fake");
  const invocation = adapter.invocation(input(task), process.execPath);
  if ("refused" in invocation) throw new Error("refused");
  const child = spawnSync(invocation.command, invocation.args, { input: invocation.stdin ?? "", env: { ...process.env, ...env }, encoding: "utf8", timeout });
  return { status: child.status, signals: read("fake", child.stdout.split("\n").filter(Boolean).map((line) => ["stdout", line]), child.status) };
};

describe("invocation", () => {
  for (const [index, entry] of fixtures.argv.entries())
    test(`${entry.client} ${entry.input.mode} #${index}`, () => {
      const expected = entry.expected.args ? { ...entry.expected, args: entry.expected.args.map((arg: string) => (arg === "$FAKE" ? FAKE : arg)) } : entry.expected;
      expect(agentAdapterV1(entry.client).invocation(entry.input, entry.binaryPath)).toEqual(expected);
    });

  for (const client of ["claude", "codex", "agy", "cursor", "fake"] as const)
    test(`${client} refuses unsafe resume ids`, () => {
      for (const resume of ["short", "--dangerously-skip-permissions", "abcdefgh; rm", "a".repeat(65)]) expect(() => agentAdapterV1(client).invocation(input("x", { resume }), "/bin/x")).toThrow();
    });

  test("binaries", () => {
    expect((["claude", "codex", "agy", "cursor"] as const).map((client) => agentAdapterV1(client).binary)).toEqual(["claude", "codex", "agy", "cursor-agent"]);
  });
});

describe("reader", () => {
  for (const entry of fixtures.streams) test(`${entry.client}: ${entry.name}`, () => expect(read(entry.client, entry.lines, entry.exit)).toEqual(entry.signals));

  test("progress notes are bounded tool names", () => {
    const [signal] = agentAdapterV1("claude").reader().line("stdout", JSON.stringify({ type: "assistant", message: { content: [{ type: "tool_use", name: "x y".repeat(100) }] } }));
    expect(signal).toEqual({ kind: "progress", note: "xy".repeat(60) });
  });
});

describe("fake agent", () => {
  test("says, needs, chains", () => {
    const { status, signals } = run("say hello\nsleep 1\nneed Bash\nchain", { SEMIO_AGENT_CHAIN: "a>b" });
    expect(status).toBe(0);
    expect(signals.slice(1)).toEqual([{ kind: "progress", note: "sleep" }, { kind: "permission", tool: "Bash" }, { kind: "result", ok: true, text: "hello\na>b" }]);
  });

  for (const [task, code, untilMs] of [["limit 1234", "usage-limit", 1234], ["logout", "not-signed-in", null], ["fail", "client-error", null]] as const)
    test(task, () => {
      const { status, signals } = run(task);
      expect(status).toBe(1);
      expect(signals.at(-1)).toMatchObject({ kind: "failure", code, untilMs });
    });

  test("hang", () => {
    const { status, signals } = run("hang", {}, 1500);
    expect(status).toBeNull();
    expect(signals.at(-1)).toMatchObject({ kind: "failure", code: "client-error" });
  });
});
