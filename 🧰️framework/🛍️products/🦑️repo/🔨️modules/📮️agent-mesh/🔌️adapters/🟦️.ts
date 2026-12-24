import { fileURLToPath } from "node:url";

/** 🤖 Names of the supported coding-agent clients. */
export type AgentClientV1 = "claude" | "codex" | "agy" | "cursor" | "fake";
/** 🔐 Permission level an agent may be started with. */
export type AgentModeV1 = "read" | "edit" | "full";
/** 🚀 Process launch description without a shell. */
export type AgentInvocationV1 = Readonly<{ command: string; args: readonly string[]; stdin: string | null; env: Readonly<Record<string, string>> }>;
/** 📡 Normalised event read from an agent CLI. */
export type AgentSignalV1 =
  | Readonly<{ kind: "session"; sessionId: string }>
  | Readonly<{ kind: "progress"; note: string }>
  | Readonly<{ kind: "permission"; tool: string }>
  | Readonly<{ kind: "result"; ok: boolean; text: string }>
  | Readonly<{ kind: "failure"; code: "not-signed-in" | "usage-limit" | "client-error"; untilMs: number | null; text: string }>;
/** 📝 What an agent is asked to do. */
export type AgentStartInputV1 = Readonly<{ task: string; mode: AgentModeV1; cwd: string; resume: string | null; maxTurns: number | null; seconds: number }>;
/** 🔌 Per-client translation between the mesh and an agent CLI. */
export interface AgentAdapterV1 {
  readonly client: AgentClientV1;
  readonly binary: string;
  invocation(input: AgentStartInputV1, binaryPath: string): AgentInvocationV1 | Readonly<{ refused: "mode-unsupported" }>;
  reader(): Readonly<{ line(stream: "stdout" | "stderr", text: string): readonly AgentSignalV1[]; end(exitCode: number | null): readonly AgentSignalV1[] }>;
}

type Json = Record<string, any>;
type Reader = ReturnType<AgentAdapterV1["reader"]>;
type Failure = Extract<AgentSignalV1, { kind: "failure" }>;

const FAKE = fileURLToPath(new URL("./🎭️fake/🟦️.ts", import.meta.url));
const MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const DAYS = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const UNITS: Record<string, number> = { d: 86_400_000, h: 3_600_000, m: 60_000, s: 1000 };
const SIGNED_OUT = /not logged in|not signed in|please run \/login|invalid api key|authentication required|authentication[_ ]failed|oauth token (has )?(expired|been revoked)|401 unauthorized|(codex|cursor-agent|agent|agy) login/i;
const LIMITED = /hit your (?:[\w-]+ ){0,4}(?:limit|spend cap)|usage limit|spend(?:ing)? limit|quota exceeded|resource_exhausted|\(429\)/i;

const wall = (ms: number, timeZone: string | undefined): number => {
  const parts = Object.fromEntries(new Intl.DateTimeFormat("en-US", { timeZone, hourCycle: "h23", year: "numeric", month: "numeric", day: "numeric", hour: "numeric", minute: "numeric", second: "numeric" }).formatToParts(ms).map((part) => [part.type, Number(part.value)]));
  return Date.UTC(parts.year, parts.month - 1, parts.day, parts.hour, parts.minute, parts.second);
};

const epoch = (local: number, timeZone: string | undefined): number => {
  const first = local - (wall(local, timeZone) - local);
  return local - (wall(first, timeZone) - first);
};

const resetAt = (text: string, now: number): number | null => {
  const stamp = /limit[^|\n]*\|(\d{10,13})/i.exec(text)?.[1];
  if (stamp) return Number(stamp) * (stamp.length > 10 ? 1 : 1000);
  const span = /(?:resets|try again) (?:in|after) ((?:\d+\s*(?:days?|hours?|hrs?|minutes?|mins?|seconds?|[dhms])\b[\s,]*(?:and\s+)?)+)/i.exec(text)?.[1];
  if (span) return [...span.matchAll(/(\d+)\s*([dhms])[a-z]*/gi)].reduce((sum, [, count, unit]) => sum + Number(count) * UNITS[unit.toLowerCase()], now);
  const found = /(?:resets|try again)(?: at)?\s+(?:(sun|mon|tue|wed|thu|fri|sat)[a-z]*,?\s+)?(?:(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\s+(\d{1,2})(?:st|nd|rd|th)?,?\s+(?:(\d{4}),?\s+)?(?:at\s+)?)?(\d{1,2})(?::(\d{2}))?\s*([ap])\.?m\b\.?(?:\s*\(([\w/+-]+)\))?/i.exec(text);
  if (!found) return null;
  const [, weekday, month, day, year, hour, minute, half, zone] = found;
  let timeZone: string | undefined = zone;
  try {
    wall(now, timeZone);
  } catch {
    timeZone = undefined;
  }
  const today = new Date(wall(now, timeZone));
  const at = (y: number, m: number, d: number) => epoch(Date.UTC(y, m, d, (Number(hour) % 12) + (half.toLowerCase() === "p" ? 12 : 0), Number(minute ?? 0)), timeZone);
  if (month) {
    const index = MONTHS.indexOf(month.toLowerCase());
    const guess = at(Number(year ?? today.getUTCFullYear()), index, Number(day));
    return year || guess > now - UNITS.d ? guess : at(today.getUTCFullYear() + 1, index, Number(day));
  }
  for (let ahead = 0; ahead <= 7; ahead++) {
    const guess = at(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate() + ahead);
    if (guess > now && (!weekday || new Date(wall(guess, timeZone)).getUTCDay() === DAYS.indexOf(weekday.toLowerCase()))) return guess;
  }
  return null;
};

const failure = (text: string, now: number, until: number | null = null): Failure => {
  const code = SIGNED_OUT.test(text) ? "not-signed-in" : until !== null || LIMITED.test(text) ? "usage-limit" : "client-error";
  return { kind: "failure", code, untilMs: code === "usage-limit" ? (until ?? resetAt(text, now)) : null, text: text.trim().slice(-2000) };
};

const parse = (text: string): Json | null => {
  try {
    const value: unknown = JSON.parse(text);
    return value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Json) : null;
  } catch {
    return null;
  }
};

const note = (name: unknown): string => String(name).replace(/[^\w.:/-]/g, "").slice(0, 120) || "tool";
const progress = (name: unknown): AgentSignalV1 => ({ kind: "progress", note: note(name) });
const permission = (tool: unknown): AgentSignalV1 => ({ kind: "permission", tool: note(tool) });
const session = (id: unknown): AgentSignalV1[] => (typeof id === "string" && id ? [{ kind: "session", sessionId: id }] : []);
const exited = (tail: readonly string[], exitCode: number | null): string => tail.join("\n").trim() || `agent ended without a result (exit ${exitCode ?? "signal"})`;
const keep = (tail: string[], text: string): void => {
  if (text.trim() && tail.push(text) > 20) tail.shift();
};

const checked = (resume: string | null): string | null => {
  if (resume !== null && !/^(?!-)[A-Za-z0-9-]{8,64}$/.test(resume)) throw new Error("invalid resume id");
  return resume;
};

const claudeReader = (now: () => number): Reader => {
  const tail: string[] = [];
  const denied = new Set<string>();
  let done = false;
  let until: number | null = null;
  const deny = (id: unknown, tool: unknown): AgentSignalV1[] => {
    const key = String(id ?? tool);
    if (denied.has(key)) return [];
    denied.add(key);
    return [permission(tool)];
  };
  return {
    line(stream, text) {
      const event = stream === "stdout" ? parse(text) : null;
      if (!event) {
        keep(tail, text);
        return [];
      }
      if (event.type === "system" && event.subtype === "init") return session(event.session_id);
      if (event.type === "system" && event.subtype === "permission_denied") return deny(event.tool_use_id, event.tool_name);
      if (event.type === "system" && event.subtype === "api_retry") {
        if (event.usage_limit?.resets_at) until = Number(event.usage_limit.resets_at) * 1000;
        return [progress("api_retry")];
      }
      if (event.type === "rate_limit_event") {
        const info = event.rate_limit_info;
        if (info?.status === "rejected") until = info.resetsAt ? Number(info.resetsAt) * 1000 : until;
        else until = null;
        return [];
      }
      if (event.type === "assistant") {
        if (event.error) keep(tail, String(event.error));
        const content: Json[] = Array.isArray(event.message?.content) ? event.message.content : [];
        return content.filter((block) => block.type === "tool_use").map((block) => progress(block.name));
      }
      if (event.type !== "result") return [];
      done = true;
      const denials = ((event.permission_denials ?? []) as Json[]).flatMap((entry) => deny(entry.tool_use_id, entry.tool_name));
      if (event.subtype === "success" && !event.is_error) return [...denials, { kind: "result", ok: true, text: String(event.result ?? "") }];
      const reason = [event.result, ...(event.errors ?? [])].filter(Boolean).join("\n") || [event.subtype, ...tail].join("\n");
      return [...denials, failure(reason, now(), event.subtype === "success" || event.subtype === "error_during_execution" ? until : null)];
    },
    end: (exitCode) => (done ? [] : [failure(exited(tail, exitCode), now(), until)]),
  };
};

const codexReader = (now: () => number): Reader => {
  const tail: string[] = [];
  const errors: string[] = [];
  let done = false;
  let answer = "";
  const refusal = (text: string): AgentSignalV1[] => {
    const tool = /([\w-]+) approval is not supported in exec mode/i.exec(text)?.[1];
    return tool ? [permission(tool)] : [];
  };
  return {
    line(stream, text) {
      const event = stream === "stdout" ? parse(text) : null;
      if (!event) {
        keep(tail, text);
        return stream === "stderr" ? refusal(text) : [];
      }
      if (event.type === "thread.started") return session(event.thread_id);
      if (event.type === "turn.started") return [progress("turn")];
      if (event.type === "error") {
        keep(errors, String(event.message ?? ""));
        return refusal(String(event.message));
      }
      if (event.type === "turn.failed") {
        done = true;
        return [failure(String(event.error?.message ?? errors.at(-1) ?? "turn failed"), now())];
      }
      if (event.type === "turn.completed") {
        done = true;
        return [{ kind: "result", ok: true, text: answer }];
      }
      const item: Json = event.item ?? {};
      if (event.type === "item.completed" && item.type === "agent_message") answer = String(item.text ?? "");
      if (item.type === "error") return refusal(String(item.message));
      return event.type === "item.started" && item.type !== "agent_message" && item.type !== "reasoning" ? [progress(item.tool ?? item.type)] : [];
    },
    end: (exitCode) => (done ? [] : [failure(exited(errors.length ? errors : tail, exitCode), now())]),
  };
};

const agyReader = (now: () => number): Reader => {
  const output: string[] = [];
  const tail: string[] = [];
  return {
    line(stream, text) {
      if (stream === "stdout") {
        output.push(text);
        return [];
      }
      keep(tail, text);
      if (!/soft[- ]?den|auto[- ]?den|permission.*(denied|required)|(denied|requires).*permission/i.test(text)) return [];
      return [permission(/\b(command|read_file|write_file|read_url|mcp)\b/.exec(text)?.[1] ?? "unknown")];
    },
    end(exitCode) {
      const text = output.join("\n").trim();
      const json = parse(text) ?? parse(output.at(-1) ?? "");
      if (json && typeof json.status === "string") {
        const ok = json.status === "SUCCESS" && exitCode === 0;
        return [...session(json.conversation_id), ok ? { kind: "result", ok, text: String(json.response ?? "") } : failure(String(json.error || json.response || exited([json.status, ...tail], exitCode)), now())];
      }
      if (exitCode === 0 && text) return [{ kind: "result", ok: true, text }];
      return [failure(exited(tail.length ? tail : text ? [text] : [], exitCode), now())];
    },
  };
};

const cursorReader = (now: () => number): Reader => {
  const tail: string[] = [];
  let done = false;
  return {
    line(stream, text) {
      const event = stream === "stdout" ? parse(text) : null;
      if (!event) {
        keep(tail, text);
        return [];
      }
      if (event.type === "system" && event.subtype === "init") return session(event.session_id);
      if (event.type === "tool_call") {
        const [key, call] = Object.entries<Json>(event.tool_call ?? {})[0] ?? ["tool", {}];
        const name = key === "function" ? call?.name : key.replace(/ToolCall$/, "");
        if (event.subtype === "started") return [progress(name)];
        return call?.result?.rejected ? [permission(name)] : [];
      }
      if (event.type !== "result") return [];
      done = true;
      return [event.is_error || event.subtype !== "success" ? failure(String(event.result || exited(tail, null)), now()) : { kind: "result", ok: true, text: String(event.result ?? "") }];
    },
    end: (exitCode) => (done ? [] : [failure(exited(tail, exitCode), now())]),
  };
};

const fakeReader = (): Reader => {
  const tail: string[] = [];
  let done = false;
  return {
    line(stream, text) {
      const event = stream === "stdout" ? parse(text) : null;
      if (!event) {
        keep(tail, text);
        return [];
      }
      done ||= event.type === "result" || event.type === "failure";
      if (event.type === "session") return session(event.sessionId);
      if (event.type === "progress") return [progress(event.note)];
      if (event.type === "permission") return [permission(event.tool)];
      if (event.type === "result") return [{ kind: "result", ok: event.ok === true, text: String(event.text) }];
      if (event.type === "failure") return [{ kind: "failure", code: event.code, untilMs: event.untilMs ?? null, text: String(event.text) }];
      return [];
    },
    end: (exitCode) => (done ? [] : [{ kind: "failure", code: "client-error", untilMs: null, text: exited(tail, exitCode) }]),
  };
};

const launch = (command: string, args: readonly string[], stdin: string | null): AgentInvocationV1 => ({ command, args, stdin, env: {} });

const ADAPTERS: Record<AgentClientV1, Readonly<{ binary: string; invocation: AgentAdapterV1["invocation"]; reader: (now: () => number) => Reader }>> = {
  claude: {
    binary: "claude",
    invocation({ task, mode, resume, maxTurns }, binaryPath) {
      const permissionMode = { read: "plan", edit: "acceptEdits", full: "bypassPermissions" }[mode];
      const id = checked(resume);
      return launch(binaryPath, ["-p", "--output-format", "stream-json", "--verbose", "--permission-mode", permissionMode, "--permission-prompts", "none", ...(maxTurns === null ? [] : ["--max-turns", String(maxTurns)]), ...(id === null ? [] : ["--resume", id])], task);
    },
    reader: claudeReader,
  },
  codex: {
    binary: "codex",
    invocation({ task, mode, cwd, resume }, binaryPath) {
      const sandbox = { read: "read-only", edit: "workspace-write", full: "danger-full-access" }[mode];
      const id = checked(resume);
      return launch(binaryPath, ["exec", "-s", sandbox, "-C", cwd, ...(id === null ? ["--json"] : ["resume", "--json", id]), "-"], task);
    },
    reader: codexReader,
  },
  agy: {
    binary: "agy",
    invocation({ task, mode, resume, seconds }, binaryPath) {
      const id = checked(resume);
      if (mode === "edit") return { refused: "mode-unsupported" };
      return launch(binaryPath, [mode === "read" ? "--sandbox" : "--dangerously-skip-permissions", "--print-timeout", `${Math.max(1, Math.ceil(seconds))}s`, ...(id === null ? [] : ["--conversation", id]), `--print=${task}`], null);
    },
    reader: agyReader,
  },
  cursor: {
    binary: "cursor-agent",
    invocation({ task, mode, cwd, resume }, binaryPath) {
      const id = checked(resume);
      const flags = mode === "read" ? ["--mode", "plan"] : mode === "full" ? ["--force"] : [];
      return launch(binaryPath, ["-p", "--output-format", "stream-json", "--trust", "--workspace", cwd, ...flags, ...(id === null ? [] : ["--resume", id]), "--", /^-|^\S*$/.test(task) ? `\n${task}` : task], null);
    },
    reader: cursorReader,
  },
  fake: {
    binary: "bun",
    invocation({ task, mode, resume }, binaryPath) {
      const id = checked(resume);
      const script = binaryPath.endsWith(".ts");
      return launch(script ? process.execPath : binaryPath, [script ? binaryPath : FAKE, "--mode", mode, ...(id === null ? [] : ["--resume", id])], task);
    },
    reader: fakeReader,
  },
};

/** 🏭 Returns the adapter of a client; `now` is the clock for usage-limit reset times. */
export const agentAdapterV1 = (client: AgentClientV1, now: () => number = Date.now): AgentAdapterV1 => {
  const { binary, invocation, reader } = ADAPTERS[client];
  return { client, binary, invocation, reader: () => reader(now) };
};
