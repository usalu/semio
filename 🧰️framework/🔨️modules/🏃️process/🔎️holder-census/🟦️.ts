/** 🔎️ The one holder census: every caller that would remove, detach or reclaim asks here who holds a file, a mount or a tree, and gets `held`, `free` or `unknown`. Only a successful run that reads the asked paths and warns about nothing of theirs answers `free`.
 * @see ./🧬️schema/🔣️.json
 * @see ./🦀️.rs
 * @see https://lsof.readthedocs.io/en/latest/manpage/ */
import { execFile, spawnSync } from "node:child_process";
import { lstatSync, readdirSync, readFileSync, readlinkSync, realpathSync, statSync } from "node:fs";
import { dirname } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const policy = schema.definitions.Policy.const, texts = schema.definitions.Texts.const;

export type HolderV1 = Readonly<{ pid: number; command: string }>;
export type HolderUnknownReasonV1 = keyof typeof texts;
export type HolderAnswerV1 = Readonly<{ kind: "held"; holders: readonly HolderV1[] } | { kind: "free" } | { kind: "unknown"; reason: HolderUnknownReasonV1; detail: string }>;
export type HolderQuestionV1 = Readonly<{ of: "paths"; paths: readonly string[] } | { of: "mount" | "tree"; paths: readonly [string] }>;
export type HolderRunV1 = Readonly<{ status: number | null; stdout: string; stderr: string; timedOut?: boolean; missing?: boolean }>;
export type HolderCommandV1 = Readonly<{ program: string; args: readonly string[]; milliseconds: number; maximumBytes: number }>;
/** 🚫️ Which holders never count: this process, a helper of the system. */
export type HolderFilterV1 = (holder: HolderV1) => boolean;

/** 🧾️ The one command that answers a question on this platform, `undefined` where nothing can ask. */
export function holderCensusCommandV1(question: HolderQuestionV1, platform: string = process.platform): HolderCommandV1 | undefined {
  if (platform === "win32") return undefined;
  return { program: platform === "darwin" ? policy.darwinProgram : policy.program, args: [...policy.arguments[question.of], ...question.paths], milliseconds: policy.milliseconds[question.of], maximumBytes: policy.maximumBytes };
}

const resolvedOrUnknown = (path: string): string | undefined => { try { return realpathSync(path); } catch { return undefined; } };

const present = (path: string): boolean => { try { lstatSync(path); return true; } catch (error) { return (error as { code?: string }).code !== "ENOENT"; } };

/** 🗺️ The question as it is put to the system: a path that does not exist has no holder and is left out; with none left, the nearest existing directory above the first one is asked, so `free` still needs a successful run. An unreachable path stays. */
export function holderAskedQuestionV1(question: HolderQuestionV1, exists: (path: string) => boolean = present): HolderQuestionV1 {
  if (question.of !== "paths" || question.paths.length === 0) return question;
  const kept = question.paths.filter(exists);
  if (kept.length === question.paths.length) return question;
  if (kept.length > 0) return { of: "paths", paths: kept };
  let above = dirname(question.paths[0]!);
  while (!exists(above) && dirname(above) !== above) above = dirname(above);
  return { of: "paths", paths: [above] };
}

/** 🔇️ The stderr of a census without the warnings about mounts that hold none of the asked paths: a network share that went away says nothing about a file elsewhere. A warning about a mount above an asked path stays, and so does every warning while an asked path cannot be resolved. `-w` would drop all of them, so no census passes it. */
export function holderCensusStderrV1(stderr: string, paths: readonly string[], real: (path: string) => string | undefined = resolvedOrUnknown): string {
  const lines = stderr.split("\n").filter(line => line !== "");
  if (lines.length === 0) return "";
  const resolved = paths.map(real);
  if (resolved.includes(undefined)) return lines.join("\n");
  const asked = [...paths, ...(resolved as string[])];
  let foreign = false;
  return lines.filter(line => {
    const at = line.startsWith(policy.foreignMountWarningHead) ? line.indexOf(policy.foreignMountWarningMount, policy.foreignMountWarningHead.length) : -1;
    if (at >= 0) {
      const mount = holderNameV1(line.slice(at + policy.foreignMountWarningMount.length)), below = mount.endsWith("/") ? mount : mount + "/";
      foreign = !asked.some(path => path === mount || path.startsWith(below));
    } else if (!/^\s/u.test(line)) foreign = false;
    return !foreign;
  }).join("\n");
}

/** 🔤️ A name as the file system holds it: the census program writes every byte outside printable ASCII as `\\xHH`, so every path with an emoji arrives escaped. */
export function holderNameV1(text: string): string {
  if (!text.includes("\\x")) return text;
  const bytes: number[] = [];
  for (let at = 0; at < text.length; ) {
    const escaped = /^\\x([0-9a-fA-F]{2})/u.exec(text.slice(at, at + 4));
    if (escaped) { bytes.push(Number.parseInt(escaped[1]!, 16)); at += 4; continue; }
    const point = String.fromCodePoint(text.codePointAt(at)!);
    bytes.push(...Buffer.from(point, "utf8"));
    at += point.length;
  }
  return Buffer.from(bytes).toString("utf8");
}

/** 📋️ The holders of `-F pc` output (`p<pid>` starts a process, `c<command>` names it), each pid once, ascending. */
export function holderRowsV1(stdout: string): readonly HolderV1[] {
  const rows = new Map<number, string>();
  let pid: number | undefined;
  for (const line of stdout.split("\n")) {
    if (/^p[0-9]+$/u.test(line)) { pid = Number(line.slice(1)); if (!rows.has(pid)) rows.set(pid, ""); }
    else if (line.startsWith("c") && pid !== undefined) rows.set(pid, line.slice(1));
  }
  return [...rows].sort(([left], [right]) => left - right).map(([pid, command]) => ({ pid, command }));
}

/** ⚖️ The answer of one finished run. Pure when `real` is. */
export function judgeHolderCensusV1(run: HolderRunV1, question: HolderQuestionV1, ignore: HolderFilterV1 = () => false, real: (path: string) => string | undefined = resolvedOrUnknown): HolderAnswerV1 {
  const unknown = (reason: HolderUnknownReasonV1, detail = ""): HolderAnswerV1 => ({ kind: "unknown", reason, detail });
  if (run.missing) return unknown("no-program");
  if (run.timedOut) return unknown("timeout");
  if (run.status === null || !policy.answeredStatuses.includes(run.status)) return unknown("failed", run.stderr.trim());
  const holders = holderRowsV1(run.stdout).filter(holder => !ignore(holder));
  if (holders.length > 0) return { kind: "held", holders };
  const warned = holderCensusStderrV1(run.stderr, question.paths, real);
  if (warned !== "") return unknown("unreadable", warned);
  return question.paths.some(path => real(path) === undefined) ? unknown("unreadable", question.paths.join(" ")) : { kind: "free" };
}

/** 💬️ Why the holders are unknown, in both languages. */
export function holderUnknownTextV1(answer: Extract<HolderAnswerV1, { kind: "unknown" }>, question: HolderQuestionV1): string {
  const values: Record<string, string> = { path: question.paths.join(" "), detail: answer.detail, seconds: String(Math.round(policy.milliseconds[question.of] / 1000)) };
  return (["en", "de"] as const).map(language => texts[answer.reason][language].replace(/<([a-z]+)>/gu, (whole, name: string) => values[name] ?? whole)).join(" / ");
}

const without: HolderAnswerV1 = { kind: "unknown", reason: "no-census", detail: "" };

/** 🔭️ Asks the system, synchronously, within the census' own time limit. */
export function askHoldersSyncV1(wanted: HolderQuestionV1, ignore?: HolderFilterV1, override?: HolderCommandV1): HolderAnswerV1 {
  const question = holderAskedQuestionV1(wanted), command = override ?? holderCensusCommandV1(question);
  if (command === undefined) return without;
  const ran = spawnSync(command.program, [...command.args], { encoding: "utf8", timeout: command.milliseconds, maxBuffer: command.maximumBytes, killSignal: "SIGKILL" });
  const code = (ran.error as { code?: string } | undefined)?.code;
  return judgeHolderCensusV1({ status: ran.status, stdout: ran.stdout ?? "", stderr: ran.stderr || (ran.error?.message ?? ""), timedOut: code === "ETIMEDOUT", missing: code === "ENOENT" }, question, ignore);
}

/** 🔭️ Asks the system without blocking; a cancelled question answers `unknown`. */
export function askHoldersV1(wanted: HolderQuestionV1, options: Readonly<{ ignore?: HolderFilterV1; signal?: AbortSignal; command?: HolderCommandV1 }> = {}): Promise<HolderAnswerV1> {
  const question = holderAskedQuestionV1(wanted), command = options.command ?? holderCensusCommandV1(question);
  if (command === undefined) return Promise.resolve(without);
  return new Promise(done => {
    execFile(command.program, [...command.args], { encoding: "utf8", timeout: command.milliseconds, maxBuffer: command.maximumBytes, killSignal: "SIGKILL", signal: options.signal }, (error, stdout, stderr) => {
      const failed = error as (Error & { code?: unknown; killed?: boolean }) | null;
      done(judgeHolderCensusV1({ status: failed === null ? 0 : typeof failed.code === "number" ? failed.code : null, stdout: String(stdout ?? ""), stderr: String(stderr ?? "") || (failed?.message ?? ""), timedOut: failed?.killed === true && !options.signal?.aborted, missing: failed?.code === "ENOENT" }, question, options.ignore));
    });
  });
}

export type HolderListingNameV1 = keyof typeof policy.listings;
/** 📚️ A listing of open files that was read: its text and whether it covers the asked paths, `false` when a warning about their mounts leaves them unread; with any warning an unresolvable path counts as unread. */
export type HolderListingV1 = Readonly<{ kind: "listed"; stdout: string; covers(paths: readonly string[]): boolean } | Extract<HolderAnswerV1, { kind: "unknown" }>>;

/** 🧾️ The command of one listing on this platform, `undefined` where nothing can list. */
export function holderListingCommandV1(name: HolderListingNameV1, values: Readonly<Record<string, string>> = {}, platform: string = process.platform): HolderCommandV1 | undefined {
  if (platform === "win32") return undefined;
  const args = policy.listings[name].map(part => part.replace(/<([a-z]+)>/gu, (whole, key: string) => values[key] ?? whole));
  return { program: platform === "darwin" ? policy.darwinProgram : policy.program, args, milliseconds: policy.listingMilliseconds, maximumBytes: policy.listingMaximumBytes };
}

/** ⚖️ One finished listing: `unknown` unless it ran to an answered status, and for a listing of the whole machine also when it is empty. Pure when `real` is. */
export function judgeHolderListingV1(name: HolderListingNameV1, run: HolderRunV1, real: (path: string) => string | undefined = resolvedOrUnknown): HolderListingV1 {
  const unknown = (reason: HolderUnknownReasonV1, detail = ""): HolderListingV1 => ({ kind: "unknown", reason, detail });
  if (run.missing) return unknown("no-program");
  if (run.timedOut) return unknown("timeout");
  if (run.status === null || !policy.answeredStatuses.includes(run.status)) return unknown("failed", run.stderr.trim());
  if (run.stdout === "" && policy.wholeListings.includes(name)) return unknown("failed", run.stderr.trim());
  return { kind: "listed", stdout: run.stdout, covers: paths => holderCensusStderrV1(run.stderr, paths, real) === "" };
}

const nothing: HolderListingV1 = { kind: "unknown", reason: "no-census", detail: "" };

/** 🔭️ Lists synchronously within the listing's own time limit. */
export function listHoldersSyncV1(name: HolderListingNameV1, values?: Readonly<Record<string, string>>, command = holderListingCommandV1(name, values)): HolderListingV1 {
  if (command === undefined) return nothing;
  const ran = spawnSync(command.program, [...command.args], { encoding: "utf8", timeout: command.milliseconds, maxBuffer: command.maximumBytes, killSignal: "SIGKILL" });
  const code = (ran.error as { code?: string } | undefined)?.code;
  return judgeHolderListingV1(name, { status: ran.status, stdout: ran.stdout ?? "", stderr: ran.stderr || (ran.error?.message ?? ""), timedOut: code === "ETIMEDOUT", missing: code === "ENOENT" });
}

/** 🔭️ Lists without blocking; a cancelled listing answers `unknown`. */
export function listHoldersV1(name: HolderListingNameV1, options: Readonly<{ values?: Readonly<Record<string, string>>; signal?: AbortSignal; milliseconds?: number }> = {}): Promise<HolderListingV1> {
  const command = holderListingCommandV1(name, options.values);
  if (command === undefined) return Promise.resolve(nothing);
  return new Promise(done => {
    execFile(command.program, [...command.args], { encoding: "utf8", timeout: options.milliseconds ?? command.milliseconds, maxBuffer: command.maximumBytes, killSignal: "SIGKILL", signal: options.signal }, (error, stdout, stderr) => {
      const failed = error as (Error & { code?: unknown; killed?: boolean }) | null;
      done(judgeHolderListingV1(name, { status: failed === null ? 0 : typeof failed.code === "number" ? failed.code : null, stdout: String(stdout ?? ""), stderr: String(stderr ?? "") || (failed?.message ?? ""), timedOut: failed?.killed === true && !options.signal?.aborted, missing: failed?.code === "ENOENT" }));
    });
  });
}

/** 🐧️ One path a process of the `/proc` table stands in, has open or has mapped. */
export type ProcPathV1 = Readonly<{ pid: number; descriptor: "cwd" | "fd" | "map"; path: string }>;
/** 🐧️ The read side of a `/proc` table. */
export type ProcTableV1 = Readonly<{ uid: number; names(): readonly string[]; owner(pid: string): number; cwd(pid: string): string; descriptors(pid: string): readonly string[]; maps(pid: string): string }>;

const systemProcTable: ProcTableV1 = {
  uid: process.getuid?.() ?? -1,
  names: () => readdirSync("/proc"),
  owner: pid => statSync(`/proc/${pid}`).uid,
  cwd: pid => readlinkSync(`/proc/${pid}/cwd`),
  descriptors: pid => readdirSync(`/proc/${pid}/fd`).flatMap(fd => { try { return [readlinkSync(`/proc/${pid}/fd/${fd}`)]; } catch (error) { if ((error as { code?: string }).code === "ENOENT") return []; throw error; } }),
  maps: pid => readFileSync(`/proc/${pid}/maps`, "utf8"),
};

/** 🐧️ Every path the processes of this machine hold, from `/proc`. A process that ended holds nothing; one of this user that cannot be read makes the answer `unknown`; one of another user that cannot be read is left out. */
export function readProcPathsV1(table: ProcTableV1 = systemProcTable): Readonly<{ kind: "listed"; paths: readonly ProcPathV1[] } | Extract<HolderAnswerV1, { kind: "unknown" }>> {
  let names: readonly string[];
  try { names = table.names().filter(name => /^[0-9]+$/u.test(name)); } catch (error) { return { kind: "unknown", reason: "no-census", detail: String(error) }; }
  const paths: ProcPathV1[] = [];
  for (const name of names) {
    const pid = Number(name);
    try {
      paths.push({ pid, descriptor: "cwd", path: table.cwd(name) });
      for (const path of table.descriptors(name)) paths.push({ pid, descriptor: "fd", path });
      for (const line of table.maps(name).split("\n")) { const at = line.indexOf("/"); if (at >= 0) paths.push({ pid, descriptor: "map", path: line.slice(at) }); }
    } catch (error) {
      const code = (error as { code?: string }).code;
      if (code === "ENOENT" || code === "ESRCH") continue;
      let own = true;
      try { own = table.owner(name) === table.uid; } catch (gone) { if ((gone as { code?: string }).code === "ENOENT") continue; }
      if (own) return { kind: "unknown", reason: "unreadable", detail: `/proc/${name}: ${code ?? String(error)}` };
    }
  }
  return { kind: "listed", paths };
}
