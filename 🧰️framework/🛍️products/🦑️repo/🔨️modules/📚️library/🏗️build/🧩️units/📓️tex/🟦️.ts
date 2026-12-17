import {mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import texSchema from "./🏃️execution/🔣️.json" with {type:"json"};
import executionSchema from "../🏃️exec/🔣️.json" with {type:"json"};
import {sha256V1} from "../🔏️key/🟦️.ts";
import {compareCodePointsV1, sortedCodePointsV1, type UnitDependencyV1, type UnitGraphV1, type UnitsPolicyV1, type UnitV1} from "../🕸️graph/🟦️.ts";
import type {ExecuteOutcomeV1, ExecuteRequestV1} from "../🏃️engine/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const rules = texSchema.definitions.Rules.const;
const compilerArguments = (source: string, output: string): string[] =>
  [rules.toolAlias, ...rules.arguments.map(part => part === "{source}" ? source : part === "{out}" ? output : part)];
const compilerEnvironment = {SOURCE_DATE_EPOCH: rules.epoch, FORCE_SOURCE_DATE: rules.forceSourceDate};

/** 📓️ Removes TeX comments (an unescaped `%` to the end of the line). */
export const stripTexCommentsV1 = (text: string): string => text.split("\n").map(line => line.replace(/(^|[^\\])((?:\\\\)*)%.*$/, "$1$2")).join("\n");
const normalize = (path: string): string => {const out: string[] = []; for (const part of path.split("\\").join("/").split("/")) {if (part === "" || part === ".") continue; if (part === "..") out.pop(); else out.push(part);} return out.join("/");};

/** 🔗️ What a document source refers to. */
export type TexReferencesV1 = {readonly inputs: readonly string[]; readonly bibliographies: readonly string[]; readonly graphics: readonly string[]; readonly packages: readonly string[]; readonly classes: readonly string[]; readonly externalDocuments: readonly string[]; readonly isDocument: boolean};
const braces = (text: string, command: string): string[] => [...text.matchAll(new RegExp(`\\\\${command}\\s*(?:\\[[^\\]]*\\])?\\s*\\{([^{}]*)\\}`, "g"))].map(match => match[1]!.trim());
/** 📎️ Scans a TeX source for the files it pulls in (`\input`, `\include`, `\subfile`, `\bibliography`, `\addbibresource`, `\includegraphics`, `\usepackage`, `\documentclass`) and for `\externaldocument` (xr) edges. */
export function scanTexV1(text: string): TexReferencesV1 {
  const clean = stripTexCommentsV1(text), split = (values: readonly string[]): string[] => values.flatMap(value => value.split(",").map(part => part.trim()).filter(Boolean));
  return {
    inputs: [...braces(clean, "input"), ...braces(clean, "include"), ...braces(clean, "subfile")], bibliographies: [...split(braces(clean, "bibliography")), ...braces(clean, "addbibresource")], graphics: braces(clean, "includegraphics"),
    packages: split([...braces(clean, "usepackage"), ...braces(clean, "RequirePackage")]), classes: [...braces(clean, "documentclass"), ...braces(clean, "LoadClass"), ...braces(clean, "LoadClassWithOptions")], externalDocuments: braces(clean, "externaldocument"), isDocument: /\\documentclass\b/.test(clean),
  };
}

/** 🧹️ The interface of a document: its auxiliary file reduced to what other documents and later passes read. `\newlabel` and `\bibcite` lines sorted (their order is an artifact of the page flow), `\@writefile{toc|lof|lot}` lines kept in order, `\bibstyle`/`\bibdata` kept; everything else (`\relax`, `\providecommand`, `\gdef`, citation order bookkeeping) dropped. */
export function normalizeTexAuxV1(aux: string): string {
  const labels: string[] = [], cites: string[] = [], rest: string[] = [];
  for (const raw of aux.split("\n")) {
    const line = raw.trim();
    if (line.startsWith("\\newlabel{")) labels.push(line);
    else if (line.startsWith("\\bibcite{")) cites.push(line);
    else if (/^\\@writefile\{(toc|lof|lot)\}/.test(line) || line.startsWith("\\bibstyle{") || line.startsWith("\\bibdata{")) rest.push(line);
  }
  return [...sortedCodePointsV1(labels), ...sortedCodePointsV1(cites), ...rest].join("\n");
}
/** 🗂️ The interface digest of an auxiliary file. */
export const texAuxDigestV1 = (aux: string): string => sha256V1("polyglot-tex-aux-v1\n" + normalizeTexAuxV1(aux));

/** 🧾️ Reads a normalized TeX auxiliary artifact, including the valid empty interface. */
export function texInterfaceArtifactV1(text: string | null | undefined): string | undefined {
  if (typeof text === "string" && Buffer.byteLength(text) <= executionSchema.definitions.Limits.const.maximumDocumentBytes && normalizeTexAuxV1(text) === text) return text;
}

export type TexWorkspaceSnapshotV1 = {readonly files: readonly string[]; readonly read: (path: string) => string};
const GRAPHIC_EXTENSIONS = ["", ".pdf", ".png", ".jpg", ".jpeg", ".eps", ".svg"];
/** 🗓️ Plans the unit graph of TeX documents: every file with `\documentclass` is a document unit owning that file; included files, bibliographies, graphics and local packages and classes are inputs, `\externaldocument` becomes an `interface` edge (interface kind `tex-aux`, closure direct: the cross references of the other document's auxiliary file). */
export function planTexUnitsV1(snapshot: TexWorkspaceSnapshotV1, options: {readonly policy: UnitsPolicyV1; readonly toolchain: string}): UnitGraphV1 {
  const files = new Set(snapshot.files), mains = sortedCodePointsV1(snapshot.files.filter(path => path.endsWith(".tex") && scanTexV1(snapshot.read(path)).isDocument));
  const idOf = (main: string): string => "tex:" + main.slice(0, -".tex".length), byStem = new Map(mains.map(main => [main.slice(0, -".tex".length), main] as const));
  const resolveFile = (directory: string, name: string, extensions: readonly string[]): string | undefined => {for (const extension of extensions) {const candidate = normalize(directory === "" ? name + extension : directory + "/" + name + extension); if (files.has(candidate)) return candidate;} return undefined;};
  const units: UnitV1[] = mains.map(main => {
    const directory = main.includes("/") ? main.slice(0, main.lastIndexOf("/")) : "", inputs = new Set<string>(), seen = new Set<string>([main]), queue = [main], dependencies = new Map<string, UnitDependencyV1>();
    while (queue.length) {
      const current = queue.pop()!, currentDirectory = current.includes("/") ? current.slice(0, current.lastIndexOf("/")) : "", refs = scanTexV1(snapshot.read(current));
      for (const [names, extensions] of [[refs.inputs, ["", ".tex"]], [refs.packages, [".sty"]], [refs.classes, [".cls"]]] as const) {
        for (const name of names) {
          const hit = resolveFile(currentDirectory, name, extensions) ?? resolveFile(directory, name, extensions);
          if (hit && !seen.has(hit)) {seen.add(hit); inputs.add(hit); queue.push(hit);}
        }
      }
      for (const name of refs.bibliographies) {const hit = resolveFile(currentDirectory, name, ["", ".bib"]) ?? resolveFile(directory, name, ["", ".bib"]); if (hit) inputs.add(hit);}
      for (const name of refs.graphics) {const hit = resolveFile(currentDirectory, name, GRAPHIC_EXTENSIONS) ?? resolveFile(directory, name, GRAPHIC_EXTENSIONS); if (hit) inputs.add(hit);}
      for (const name of refs.externalDocuments) {const stem = normalize(directory === "" ? name : directory + "/" + name), other = byStem.get(stem); if (other && other !== main) dependencies.set(idOf(other), {unit: idOf(other), use: "interface"});}
    }
    const stem = main.slice(main.lastIndexOf("/") + 1, -".tex".length);
    return {
      id: idOf(main), language: "tex", kind: "document", label: main, sources: [main], inputs: sortedCodePointsV1(inputs), dependencies: [...dependencies.values()].sort((a, b) => compareCodePointsV1(a.unit, b.unit)), externals: [],
      interface: {kind: rules.interface}, outputs: [`${stem}.pdf`], toolchain: {id: options.toolchain, parts: []},
      action: {argv: compilerArguments(main,"{out}"), env: {...compilerEnvironment, SEMIO_TEX_STEM: stem}},
    };
  });
  return {version: 1, units};
}

const pathAllowed = (name: string): boolean => Buffer.byteLength(name) <= rules.maximumPathBytes && !name.startsWith("-") && !/[\\:\0]/.test(name)
  && name.split("/").every(part => part !== "" && part !== "." && part !== "..");
const bibliography = (root: string, signal: AbortSignal): string | undefined => {
  const pending = [root], found: string[] = [];
  let count = 0;
  for (let directory; (directory = pending.pop()) !== undefined;) {
    for (const entry of readdirSync(directory, {withFileTypes: true})) {
      signal.throwIfAborted();
      if (++count > rules.maximumOutputs) throw refuseBuildV1("failed","units.too-many-tex-compiler-outputs");
      const path = join(directory, entry.name);
      if (entry.isDirectory()) pending.push(path);
      else if (entry.isFile() && path.endsWith(".bbl")) found.push(path);
    }
  }
  return found.sort(compareCodePointsV1)[0];
};
/** 🏭️ The process effect of the TeX executor. */
export type TexRunnerV1 = (argv: readonly string[], options: {readonly cwd: string; readonly env: Readonly<Record<string, string>>; readonly signal: AbortSignal}) => Promise<{readonly code: number; readonly output: string}>;
/** 🔨️ Executes a document in a private source tree and captures its bibliography, PDF and auxiliary interface. */
export function texUnitExecutorV1(options: {readonly workspace: string; readonly outputRoot: string; readonly run: TexRunnerV1}): (request: ExecuteRequestV1) => Promise<ExecuteOutcomeV1> {
  return async request => {
    const {unit, signal} = request, stage = join(options.outputRoot, sha256V1(unit.id).slice(0, 24)), started = performance.now();
    const source = join(stage, "source"), out = join(stage, "out"), main = unit.sources[0] ?? "";
    if (unit.sources.length !== 1 || !pathAllowed(main) || !main.endsWith(".tex") || unit.id !== "tex:" + main.slice(0, -4)) throw refuseBuildV1("invalid","units.invalid-tex-document-source");
    const stem = main.slice(main.lastIndexOf("/") + 1, -4);
    rmSync(stage, {recursive: true, force: true}); mkdirSync(out, {recursive: true});
    const names = new Set<string>();
    const put = (name: string, contents: string | Uint8Array) => {
      signal.throwIfAborted();
      const target = join(source, name), key = name.toLowerCase();
      if (!pathAllowed(name) || Buffer.byteLength(target) > rules.maximumPathBytes || names.has(key)) throw refuseBuildV1("invalid","units.invalid-or-colliding-tex-source-path");
      names.add(key);
      mkdirSync(dirname(target), {recursive: true});
      writeFileSync(target, contents, {flag:"wx"});
    };
    for (const name of [main, ...unit.inputs]) {
      if (!pathAllowed(name)) throw refuseBuildV1("invalid","units.invalid-tex-input-path");
      try {put(name, readFileSync(join(options.workspace, name)));}
      catch (error) {if (name === main || (error as NodeJS.ErrnoException).code !== "ENOENT") throw error;}
    }
    for (const dependency of request.dependencies) {
      if (dependency.use !== "interface") continue;
      const artifact = texInterfaceArtifactV1(dependency.artifact);
      if (artifact === undefined || !dependency.unit.startsWith("tex:")) throw refuseBuildV1("invalid","units.invalid-tex-dependency-interface");
      put(dependency.unit.slice(4) + ".aux", artifact);
    }
    const result = await options.run(compilerArguments(main,out), {cwd: source, env: compilerEnvironment, signal}), milliseconds = Math.round(performance.now() - started);
    signal.throwIfAborted();
    if (result.code !== 0) return {ok: false, diagnostics: result.output.trim(), outputs: sha256V1("failed:" + result.output), interface: null, milliseconds};
    const aux = join(out, stem + ".aux"), bbl = bibliography(out, signal), pdf = join(out, stem + ".pdf");
    let auxText = "";
    try {auxText = readFileSync(aux, "utf8");} catch {return {ok: false, diagnostics: `no ${stem}.aux was kept`, outputs: sha256V1("missing"), interface: null, milliseconds};}
    return {ok: true, diagnostics: "", outputs: sha256V1([bbl ? sha256V1(readFileSync(bbl)) : "", sha256V1(readFileSync(pdf))].join("\n")), interface: texAuxDigestV1(auxText), artifact: normalizeTexAuxV1(auxText), milliseconds};
  };
}
