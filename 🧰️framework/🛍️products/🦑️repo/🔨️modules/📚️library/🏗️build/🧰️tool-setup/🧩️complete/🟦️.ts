/** 🧩️ The completeness policy a tool row declares for its installed copy. */
export type ToolCompleteSpecV1 = Readonly<{programs: readonly string[]; banner: string; run: readonly string[]; components: readonly string[]; targets: readonly string[]; aliases: Readonly<Record<string, string>>}>;

/** 🔬️ What one query of the manager answered: its exit status (`null` when it could not run) and its complete output. */
export type ToolQueryResultV1 = Readonly<{exit: number | null; output: string}>;

/** 📥️ The answers of every query of one completeness check. */
export type ToolCompleteResultsV1 = Readonly<{programs: Readonly<Record<string, ToolQueryResultV1>>; components: ToolQueryResultV1; targets: ToolQueryResultV1}>;

/** 📜️ The components and targets a toolchain manifest pins. */
export type ToolchainRequirementsV1 = Readonly<{components: readonly string[]; targets: readonly string[]}>;

const strip = (line: string): string => {
  let quote = "";
  for (let index = 0; index < line.length; index++) {
    const character = line[index]!;
    if (quote !== "") quote = character === quote ? "" : quote;
    else if (character === "\"" || character === "'") quote = character;
    else if (character === "#") return line.slice(0, index);
  }
  return line;
};

const strings = (text: string): string[] => [...text.matchAll(/"([^"]*)"|'([^']*)'/gu)].map(match => match[1] ?? match[2]!);

/** 📖️ Reads the `components` and `targets` arrays of the `[toolchain]` table of a rust-toolchain.toml. */
export function toolchainRequirementsV1(manifest: string): ToolchainRequirementsV1 {
  const found: Record<string, string[]> = {components: [], targets: []}, lines = manifest.split(/\r\n|\n|\r/u);
  let table = "";
  for (let index = 0; index < lines.length; index++) {
    const line = strip(lines[index]!).trim();
    if (line.startsWith("[")) {
      table = line.replace(/^\[+|\]+$/gu, "").trim();
      continue;
    }
    const key = /^(components|targets)\s*=\s*\[(.*)$/u.exec(line);
    if (table !== "toolchain" || key === null) continue;
    let body = key[2]!;
    while (!body.includes("]") && index + 1 < lines.length) body += "\n" + strip(lines[++index]!);
    found[key[1]!] = strings(body.slice(0, body.indexOf("]") < 0 ? undefined : body.indexOf("]")));
  }
  return Object.freeze({components: Object.freeze(found.components!), targets: Object.freeze(found.targets!)});
}

const fill = (template: string, values: Readonly<Record<string, string>>): string => template.replace(/\{([a-z]+)\}/gu, (all, name: string) => values[name] ?? all);

/** 🛰️ The child arguments of every query of one completeness check for a pinned toolchain. */
export function toolchainQueriesV1(spec: ToolCompleteSpecV1, pin: string): Readonly<{programs: readonly Readonly<{program: string; arguments: readonly string[]}>[]; components: readonly string[]; targets: readonly string[]}> {
  const expand = (arguments_: readonly string[], program = "") => arguments_.map(argument => fill(argument, {pin, program}));
  return Object.freeze({programs: spec.programs.map(program => Object.freeze({program, arguments: expand(spec.run, program)})), components: expand(spec.components), targets: expand(spec.targets)});
}

const lines = (result: ToolQueryResultV1): string[] => result.exit === 0 ? result.output.split(/\r\n|\n|\r/u).map(line => line.trim()).filter(line => line !== "") : [];

/** 🩺️ Names what an installed toolchain lacks: `program:<name>` for a program that does not run, `component:<name>` and `target:<name>` for what its manifest pins and the manager does not list; empty when it is complete. */
export function toolchainMissingV1(spec: ToolCompleteSpecV1, manifest: string, results: ToolCompleteResultsV1): readonly string[] {
  const missing: string[] = [], required = toolchainRequirementsV1(manifest), targets = new Set(lines(results.targets)), components = new Set(lines(results.components));
  for (const program of spec.programs) {
    const banner = fill(spec.banner, {program}), answer = results.programs[program];
    const runs = answer !== undefined && answer.exit === 0 && answer.output.split(/\r\n|\n|\r/u).some(line => line.startsWith(banner) && /^[0-9]/u.test(line.slice(banner.length)));
    if (!runs) missing.push("program:" + program);
  }
  for (const name of required.components) {
    const names = [name, ...spec.aliases[name] === undefined ? [] : [spec.aliases[name]!]];
    if (!names.some(candidate => components.has(candidate) || [...targets].some(target => components.has(candidate + "-" + target)))) missing.push("component:" + name);
  }
  for (const name of required.targets) if (!targets.has(name)) missing.push("target:" + name);
  return Object.freeze(missing);
}
