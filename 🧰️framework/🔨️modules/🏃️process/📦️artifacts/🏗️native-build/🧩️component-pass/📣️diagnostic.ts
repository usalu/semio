import { nativeBuildDiagnosticLinesV1 } from "../📣️diagnostics/🟦️.ts";

/** 📏️ The bounds of the collected compiler errors: lines per compile unit, lines overall and characters per line. */
export type CompilerErrorLimitsV1 = Readonly<{ unitLines: number; totalLines: number; lineChars: number }>;

/** 🧷️ The compiler errors of one driver run: every new one is printed as it arrives; the report and the thrown failure hold those of the latest attempt of each pass. */
export type CompilerErrorsV1 = Readonly<{
  pass: (id: string) => Readonly<{ attempt: () => (message: unknown) => void; count: () => number }>;
  report: () => readonly string[];
  failure: (maximumLines: number) => readonly string[];
}>;

const controlCharacters = /\x1b\[[0-9;]*m|[\x00-\x08\x0b-\x1f\x7f-\x9f]/gu;

/** 🚨️ Collects the rendered text of Cargo's error-level `compiler-message` records, deduplicated by unit and text across attempts and passes and bounded by `limits`; warnings and failure notes are left to the log file.
 * @see https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages */
export function createCompilerErrorsV1(input: Readonly<{ limits: CompilerErrorLimitsV1; write: (line: string) => void; environment?: Readonly<Record<string, string | undefined>> }>): CompilerErrorsV1 {
  const { limits, write } = input, blocks = new Map<string, Readonly<{ lines: readonly string[]; omitted: number }>>(), units = new Map<string, number>(), scopes: Set<string>[] = [];
  const say = (key: "compilerErrors" | "diagnosticsHidden", count: number): readonly string[] => nativeBuildDiagnosticLinesV1(key, { count }, input.environment);
  let kept = 0;
  const observe = (pass: string, keys: Set<string>, value: unknown): void => {
    const row = value as { reason?: unknown; package_id?: unknown; target?: { name?: unknown }; message?: { level?: unknown; message?: unknown; rendered?: unknown } } | null | undefined;
    const level = row?.message?.level;
    if (row?.reason !== "compiler-message" || typeof level !== "string" || !level.startsWith("error")) return;
    const text = (field: unknown): string => typeof field === "string" ? field : "";
    const unit = `${text(row.package_id).split("#")[1] ?? text(row.package_id)} ${text(row.target?.name)}`.replace(controlCharacters, "");
    const rendered = (text(row.message!.rendered) || `error: ${text(row.message!.message)}`).replace(controlCharacters, "").split("\n").filter((line) => line.trim());
    const key = JSON.stringify([unit, rendered]);
    keys.add(key);
    if (blocks.has(key)) return;
    const used = units.get(unit) ?? 0, room = Math.max(0, Math.min(limits.unitLines - used, limits.totalLines - kept));
    const lines = rendered.slice(0, room).map((line) => `[${pass}] ${unit}: ${line.length > limits.lineChars ? `${line.slice(0, limits.lineChars)}…` : line}`);
    units.set(unit, used + lines.length);
    kept += lines.length;
    blocks.set(key, { lines, omitted: rendered.length - lines.length });
    for (const line of lines) write(line);
    if (rendered.length > lines.length) for (const line of say("diagnosticsHidden", rendered.length - lines.length)) write(line);
  };
  const current = () => [...blocks].filter(([key]) => scopes.some((keys) => keys.has(key))).map(([, block]) => block);
  const bounded = (maximumLines: number): readonly string[] => {
    const live = current(), lines = live.flatMap((block) => block.lines), hidden = live.reduce((sum, block) => sum + block.omitted, 0) + Math.max(0, lines.length - maximumLines);
    return [...lines.slice(0, maximumLines), ...hidden ? say("diagnosticsHidden", hidden) : []];
  };
  return Object.freeze({
    pass: (id: string) => {
      const keys = new Set<string>();
      scopes.push(keys);
      return Object.freeze({
        attempt: () => { keys.clear(); return (value: unknown) => observe(id, keys, value); },
        count: () => keys.size,
      });
    },
    report: () => bounded(limits.totalLines),
    failure: (maximumLines: number) => current().length ? [...say("compilerErrors", current().length), ...bounded(maximumLines)] : [],
  });
}

/** ⏳️ What a failed Cargo pass shows of its stderr. A pass that ended only on compiler admission also ends with Cargo's `could not compile` and status 101; those lines give way to a notice, so it never reads as a compile error. */
export function nativeBuildPassEvidenceV1(input: Readonly<{ tempfail: boolean; status: number | null; errorLines: readonly string[]; stderrTail: readonly string[]; environment?: Readonly<Record<string, string | undefined>> }>): Readonly<{ errorLines: readonly string[]; stderrTail: readonly string[] }> {
  if (!input.tempfail) return { errorLines: input.errorLines, stderrTail: input.stderrTail };
  return {
    errorLines: [],
    stderrTail: [...nativeBuildDiagnosticLinesV1("compilerAdmissionExit", { count: input.status ?? 0 }, input.environment), ...input.stderrTail.filter((line) => !line.startsWith("error: could not compile"))],
  };
}
