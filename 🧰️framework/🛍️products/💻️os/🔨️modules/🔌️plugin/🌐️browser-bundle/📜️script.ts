import { readNativeCallerAuthorityV1, bundleVirtualJavaScript } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {scriptCompilerAdmissionControlV1,type CompilerAdmissionControl} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { readBuildMode } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {captureOwnedProcess} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withIssuedResourceOperationV1,withScriptInvocationSignalV1,SCRIPT_PROCESS_INVOCATION_ENV,createScriptProcessEnvelope,receiveScriptProcessInvocation,withScriptProcessEnvelope} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { exactExecutableFingerprint } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️laws/🟦️.ts";
/** 🌐️ Build-time closure and isolation laws for browser component factories. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { deflateRawSync } from "node:zlib";
import { lstatSync, mkdtempSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import ts from "typescript";
import browserBundleSchema from "./🧬️schema/🔣️.json" with { type: "json" };
import { browserWasiInterfaces } from "./🌐️wasi/🟦️.ts";
import { DOCUMENT_BROWSER_ACTOR_MAX_BYTES as browserActorMaximumBytes } from "../../../../../📦️packages/🟦️typescript/📇️directory/🧬️schema/🌐️browser-actor/🟦️.ts";
import { browserActorModuleSource } from "./🧩️actor-module/🟦️.ts";
import { readStableBuildFile } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/🟦️.ts";
import { canonicalJson } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️authoring/🟦️.ts";
import { isMainModuleV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import { routeRegisteredCommandV1, startToolV1, toolExitV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

export type BrowserComponentCore = Readonly<{ name: string; bytes: Uint8Array }>;
export type BrowserComponentFactoryControl = Readonly<{ importInterfaces?: readonly string[]; cancelled?: () => boolean; progress?: (completedBytes: number, totalBytes: number) => void }>;
export type BrowserActorPort = import("./🌐️host/🟦️.ts").BrowserHostPort & Readonly<{ wasi?: import("./🌐️wasi/🟦️.ts").BrowserWasiPort }>;
export type BrowserActorPhysicalInputV1 = Readonly<{ logicalPath:string;path:string;sha256:string;byteLength:number }>;
export type ClosedBrowserActorArtifactV1 = Readonly<{ schema: "semio.os.closed-browser-actor.v1"; codegenPolicy: "semio.os.browser-jco-1.39.0-jspi.v1"; policySha256: string; policyCanonical: string; componentSha256: string; sha256: string; byteLength: number; importInterfaces: readonly string[]; bytes: Uint8Array; producer: Readonly<{runtime: Readonly<{path:string;sha256:string;byteLength:number}>;inputs:readonly BrowserActorPhysicalInputV1[];compiler:Readonly<{bytes:Uint8Array;sha256:string;byteLength:number}>}> }>;
export type BrowserActorBuildControl = Readonly<{ cancelled?: () => boolean; progress?: (phase: "snapshot" | "policy" | "codegen" | "closure" | "hash", completedBytes: number, totalBytes: number) => void }>;

const browserActorRequireV1=createRequire(fileURLToPath(import.meta.url)) as NodeRequire & {resolveAdmitted?:(specifier:string)=>string};
if(import.meta.semioCapturedImplementationIdentity!==undefined&&!browserActorRequireV1.resolveAdmitted)throw Error("Captured actor package resolver required");
const browserBundleDirectory = dirname(fileURLToPath(import.meta.url));
const browserActorRepoRoot = resolve(browserBundleDirectory, "../../../../../..");
let retainedActorCapturedWorkerV1=false;
const browserActorToolchain = Object.freeze({ ...browserBundleSchema.$defs.BrowserActorToolchain.const, packages: Object.freeze(browserBundleSchema.$defs.BrowserActorToolchain.const.packages.map(row => Object.freeze({ ...row }))) });

type SchemaValidator = ((value: unknown) => boolean) & { readonly errors?: unknown };

/** 🧬️ Compiles one named export of the browser-bundle schema module against the repository draft-07 dialect. */
export async function browserBundleValidator(exportId: string): Promise<SchemaValidator> {
  const { default: Ajv } = await import("ajv");
  const document = JSON.parse(readFileSync(join(browserBundleDirectory, "🧬️schema/🔣️.json"), "utf8"));
  const ajv = new Ajv({ strict: true, allErrors: true });
  ajv.addSchema(document);
  const validate = ajv.getSchema(`${document.$id}#/$defs/${exportId}`);
  if (!validate) throw new Error(`browser bundle schema: unknown export ${exportId}`);
  return validate as SchemaValidator;
}
let browserActorBuildOccupied = false;
export const browserActorInterfaces = Object.freeze(["semio:framework/pure@1.0.0", "semio:framework/host-async@1.0.0", ...browserWasiInterfaces].sort());
export const browserActorAsyncImports = Object.freeze([
  "wasi:io/poll#poll", "wasi:io/poll#[method]pollable.block",
  "wasi:io/streams#[method]input-stream.blocking-read", "wasi:io/streams#[method]input-stream.blocking-skip",
  "wasi:io/streams#[method]output-stream.blocking-flush", "wasi:io/streams#[method]output-stream.blocking-write-and-flush",
  "wasi:io/streams#[method]output-stream.blocking-write-zeroes-and-flush", "wasi:io/streams#[method]output-stream.blocking-splice",
]);

export type BrowserActorImportAdmissionV1 = Readonly<{ admitted: readonly string[]; refused: readonly string[] }>;

/** 🔖️ The admitted spelling the pinned codegen maps one imported interface to: the exact admitted name, else the one admitted
 * version of the same interface that is semver-compatible with it (`0.x` pins the minor), else none. */
function browserActorAdmittedSpelling(name: string): string | undefined {
  if (browserActorInterfaces.includes(name)) return name;
  const split = (value: string) => {
    const at = value.lastIndexOf("@");
    const version = at < 0 ? undefined : /^(\d+)\.(\d+)\.(\d+)$/.exec(value.slice(at + 1));
    return { base: at < 0 ? value : value.slice(0, at), major: version?.[1], minor: version?.[2] };
  };
  const imported = split(name);
  if (imported.major === undefined) return undefined;
  const compatible = browserActorInterfaces.filter(candidate => {
    const admitted = split(candidate);
    return admitted.base === imported.base && admitted.major === imported.major && (imported.major !== "0" || admitted.minor === imported.minor);
  });
  return compatible.length === 1 ? compatible[0] : undefined;
}

/** 🛂️ The root imports of one component that the browser codegen must bind (every imported instance whose type exports a function
 * or a resource, and every root function), each mapped to its admitted spelling or refused. It reads only the component's own type,
 * import, alias and export sections and never runs codegen, so a publication checks every package's deliverable in milliseconds before
 * any release build; the closed-actor build asserts the codegen's own import manifest equals it.
 * @see https://github.com/WebAssembly/component-model/blob/main/design/mvp/Binary.md */
export function browserActorImportAdmissionV1(component: Uint8Array): BrowserActorImportAdmissionV1 {
  const denied = (): never => { throw new Error("browser actor import admission: malformed component"); };
  if (!(component instanceof Uint8Array) || component.byteLength < 8 || ![0, 97, 115, 109, 13, 0, 1, 0].every((value, index) => component[index] === value)) return denied();
  let at = 8;
  const byte = (): number => (at < component.byteLength ? component[at++]! : denied());
  const u32 = (): number => {
    let result = 0, shift = 0, next: number;
    do { next = byte(); if (shift > 28) denied(); result += (next & 0x7f) * 2 ** shift; shift += 7; } while (next & 0x80);
    return result;
  };
  const skipLeb = (): void => { while (byte() & 0x80); };
  const text = (): string => {
    const length = u32();
    if (at + length > component.byteLength) denied();
    const value = new TextDecoder("utf-8", { fatal: true }).decode(component.subarray(at, at + length));
    at += length;
    return value;
  };
  const vector = (each: () => void): void => { for (let count = u32(); count > 0; count--) each(); };
  const optional = (each: () => void): void => { const flag = byte(); if (flag === 1) each(); else if (flag !== 0) denied(); };
  const externName = (): string => (byte() <= 1 ? text() : denied());
  const externDesc = (): Readonly<{ kind: "func" | "resource" | "instance" | "type" | "other"; index: number }> => {
    const sort = byte();
    if (sort === 0x00) { if (byte() !== 0x11) denied(); return { kind: "other", index: u32() }; }
    if (sort === 0x01) return { kind: "func", index: u32() };
    if (sort === 0x02) { if (byte() === 0x00) u32(); else skipLeb(); return { kind: "other", index: 0 }; }
    if (sort === 0x03) return byte() === 0x00 ? { kind: "type", index: u32() } : { kind: "resource", index: 0 };
    if (sort === 0x04) return { kind: "other", index: u32() };
    if (sort === 0x05) return { kind: "instance", index: u32() };
    return denied();
  };
  const alias = (): boolean => {
    const sort = byte();
    if (sort === 0x00) byte();
    const target = byte();
    if (target === 0x00 || target === 0x01) { u32(); text(); } else if (target === 0x02) { u32(); u32(); } else denied();
    return sort === 0x03;
  };
  const coreType = (): void => {
    const form = byte();
    if (form === 0x60) { vector(skipLeb); vector(skipLeb); return; }
    if (form !== 0x50) return denied();
    vector(() => {
      const declaration = byte();
      if (declaration === 0x01) return coreType();
      if (declaration === 0x02) { byte(); if (byte() !== 0x01) denied(); u32(); u32(); return; }
      if (declaration !== 0x00 && declaration !== 0x03) return denied();
      if (declaration === 0x00) text();
      text();
      const kind = byte();
      if (kind === 0x00) u32();
      else if (kind === 0x04) { byte(); u32(); }
      else if (kind === 0x01) { skipLeb(); const flags = byte(); u32(); if (flags & 1) u32(); }
      else if (kind === 0x02) { const flags = byte(); u32(); if (flags & 1) u32(); }
      else if (kind === 0x03) { skipLeb(); byte(); }
      else denied();
    });
  };
  const valueType = (): void => {
    const form = byte();
    if ((form >= 0x73 && form <= 0x7f) || form === 0x64) return;
    if (form === 0x72) return vector(() => { text(); skipLeb(); });
    if (form === 0x71) return vector(() => { text(); optional(skipLeb); if (byte() !== 0x00) denied(); });
    if (form === 0x70 || form === 0x6b) return skipLeb();
    if (form === 0x67) { skipLeb(); u32(); return; }
    if (form === 0x6f) return vector(skipLeb);
    if (form === 0x6e || form === 0x6d) return vector(() => void text());
    if (form === 0x6a) { optional(skipLeb); optional(skipLeb); return; }
    if (form === 0x69 || form === 0x68) return void u32();
    if (form === 0x66 || form === 0x65) return optional(skipLeb);
    return denied();
  };
  const declarations = (nested: "instance" | "component"): boolean => {
    let bearing = false;
    vector(() => {
      const declaration = byte();
      if (declaration === 0x00) return coreType();
      if (declaration === 0x01) return void definedType();
      if (declaration === 0x02) return void alias();
      if (declaration === 0x03 && nested === "component") { externName(); externDesc(); return; }
      if (declaration !== 0x04) return denied();
      externName();
      const { kind } = externDesc();
      if (kind === "func" || kind === "resource") bearing = true;
    });
    return bearing;
  };
  const definedType = (): boolean => {
    const form = component[at];
    if (form === 0x42) { at++; return declarations("instance"); }
    if (form === 0x41) { at++; declarations("component"); return false; }
    if (form === 0x40 || form === 0x43) {
      at++;
      vector(() => { text(); skipLeb(); });
      const results = byte();
      if (results === 0x00) skipLeb(); else if (results === 0x01) vector(() => { text(); skipLeb(); }); else denied();
      return false;
    }
    if (form === 0x3f || form === 0x3e) { at++; if (byte() !== 0x7f) denied(); optional(() => void u32()); if (form === 0x3e) optional(() => void u32()); return false; }
    valueType();
    return false;
  };
  const bearingTypes: boolean[] = [];
  const bound = new Set<string>();
  while (at < component.byteLength) {
    const section = byte(), size = u32(), end = at + size;
    if (end > component.byteLength) denied();
    if (section === 7) vector(() => void bearingTypes.push(definedType()));
    else if (section === 6) vector(() => { if (alias()) bearingTypes.push(false); });
    else if (section === 10) vector(() => {
      const name = externName();
      const { kind, index } = externDesc();
      if (kind === "type" || kind === "resource") bearingTypes.push(false);
      if (kind === "func" || (kind === "instance" && (index < bearingTypes.length ? bearingTypes[index] : denied()))) bound.add(name);
    });
    else if (section === 11) vector(() => { externName(); const sort = byte(); if (sort === 0x00) byte(); u32(); optional(() => void externDesc()); if (sort === 0x03) bearingTypes.push(false); });
    if (section === 6 || section === 7 || section === 10 || section === 11) { if (at !== end) denied(); }
    at = end;
  }
  const admitted = new Set<string>(), refused = new Set<string>();
  for (const name of bound) { const spelling = browserActorAdmittedSpelling(name); if (spelling) admitted.add(spelling); else refused.add(name); }
  return Object.freeze({ admitted: Object.freeze([...admitted].sort()), refused: Object.freeze([...refused].sort()) });
}

type BrowserActorCodegenManifest = Readonly<{ version: string; runtime: string; importInterfaces: readonly string[]; files: readonly string[] }>;

/** 🚪️ Admits exact canonical generated-file and interface names independently of the codegen subprocess. */
export function parseBrowserActorCodegenManifest(value: unknown): BrowserActorCodegenManifest {
  const denied = (): never => { throw new Error("browser actor artifact: invalid generated manifest"); };
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).sort().join(",") !== "files,importInterfaces,runtime,version") return denied();
  const record = value as Record<string, unknown>;
  if (record.version !== browserActorToolchain.packages[0].version || record.runtime !== browserActorToolchain.runtime) return denied();
  const strings = (value: unknown, maximum: number, valid: (entry: string) => boolean): readonly string[] => {
    if (!Array.isArray(value) || value.length > maximum || !value.every((entry, index) => typeof entry === "string" && valid(entry) && (index === 0 || value[index - 1] < entry))) return denied();
    return Object.freeze([...value]);
  };
  const importInterfaces = strings(record.importInterfaces, browserActorInterfaces.length, name => browserActorInterfaces.includes(name));
  const files = strings(record.files, 65, name => name === "browser-actor.js" || /^browser-actor\.core\d*\.wasm$/.test(name));
  if (files.length < 2 || files.filter(name => name === "browser-actor.js").length !== 1) return denied();
  return Object.freeze({ version: browserActorToolchain.packages[0].version, runtime: browserActorToolchain.runtime, importInterfaces, files });
}

/** 🧊️ Replaces the compiler's exact two file loaders with captured core bytes and rejects residual module IO. */
export function closeBrowserCodegenModule(source: string, cores: readonly BrowserComponentCore[]): string {
  const denied = (): never => { throw new Error("browser actor artifact: compiler capsule"); };
  if (Buffer.byteLength(source) > 8 * 1024 * 1024 || /source(?:Mapping)?URL\s*=/.test(source) || cores.length !== 2) return denied();
  const inputs = new Map<string, Uint8Array>();
  let total = 0;
  for (const core of cores) {
    if (!/^js-component-bindgen-component\.core(2)?\.wasm$/.test(core.name) || inputs.has(core.name) || !(core.bytes instanceof Uint8Array) || core.bytes.byteLength < 8 || core.bytes.byteLength > browserActorMaximumBytes - total) return denied();
    total += core.bytes.byteLength;
    inputs.set(core.name, core.bytes);
  }
  if (Buffer.byteLength(source) + Math.ceil(total / 3) * 4 + 1024 > browserActorMaximumBytes) return denied();
  const parse = (text: string): ts.SourceFile => {
    const parsed = ts.createSourceFile("compiler.js", text, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
    if ((parsed as ts.SourceFile & { parseDiagnostics: readonly unknown[] }).parseDiagnostics.length) return denied();
    return parsed;
  };
  const parsed = parse(source);
  const loaders = parsed.statements.filter((node): node is ts.FunctionDeclaration => ts.isFunctionDeclaration(node) && node.name?.text === "fetchCompile");
  if (loaders.length !== 1) return denied();
  const loader = loaders[0], edits: { start: number; end: number; text: string }[] = [];
  if (!loader) return denied();
  const used = new Set<string>();
  let references = 0, imports = 0;
  const visit = (node: ts.Node): void => {
    if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier) return denied();
    if (ts.isIdentifier(node) && node.text === "fetchCompile") references++;
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) {
      const argument = node.arguments[0];
      if (node.pos < loader.pos || node.end > loader.end || node.arguments.length !== 1 || !argument || !ts.isStringLiteral(argument) || argument.text !== "node:fs/promises") return denied();
      imports++;
    }
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "URL") {
      const [name, base] = node.arguments ?? [];
      if (node.arguments?.length !== 2 || !name || !ts.isStringLiteral(name) || !name.text.startsWith(".") || !base || !ts.isPropertyAccessExpression(base) || base.name.text !== "url" || !ts.isMetaProperty(base.expression) || base.expression.keywordToken !== ts.SyntaxKind.ImportKeyword || !ts.isCallExpression(node.parent) || !ts.isIdentifier(node.parent.expression) || node.parent.expression.text !== "fetchCompile" || node.parent.arguments.length !== 1) return denied();
      const key = name.text.slice(2), bytes = inputs.get(key);
      if (!bytes || used.has(key)) return denied();
      used.add(key);
      edits.push({ start: node.getStart(parsed), end: node.end, text: JSON.stringify(Buffer.from(bytes).toString("base64")) });
    }
    ts.forEachChild(node, visit);
  };
  visit(parsed);
  if (used.size !== 2 || references !== 3 || imports !== 1) return denied();
  edits.push({ start: loader.getStart(parsed), end: loader.end, text: "async function fetchCompile(encoded) { const bytes = Uint8Array.from(atob(encoded), value => value.charCodeAt(0)); try { return await WebAssembly.compile(bytes); } finally { bytes.fill(0); } }" });
  let output = source;
  for (const edit of edits.sort((left, right) => right.start - left.start)) output = output.slice(0, edit.start) + edit.text + output.slice(edit.end);
  const closed = parse(output);
  const validate = (node: ts.Node): void => {
    if (ts.isMetaProperty(node) || (ts.isIdentifier(node) && ["fetch", "URL"].includes(node.text)) || (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) || ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier)) return denied();
    ts.forEachChild(node, validate);
  };
  validate(closed);
  return output;
}

type BrowserCodegenSourceDigest = Readonly<{ logicalPath: string; sha256: string; byteLength: number }>;
type BrowserActorRuntimeSnapshot = ReadonlyMap<string, Readonly<{ bytes: Uint8Array; path: string; row: BrowserCodegenSourceDigest }>>;

/** 🫙️ Captures the only two first-party actor runtime modules before asynchronous code generation. */
export function captureBrowserActorRuntime(root: string, check: () => void): BrowserActorRuntimeSnapshot {
  const admission = { remaining: 1024 * 1024 };
  return new Map(["host", "wasi"].map(name => {
    const logicalPath = `🌐️${name}/🟦️.ts`;
    const bytes = readStableBuildFile(join(root, logicalPath), 512 * 1024, admission, check);
    return [name, Object.freeze({ bytes, path: resolve(root,logicalPath), row: Object.freeze({ logicalPath: "browser/" + logicalPath, sha256: createHash("sha256").update(bytes).digest("hex"), byteLength: bytes.byteLength }) })];
  }));
}

/** 🔏️ Owns a canonical immutable policy value and its content digest independently of evidence files. */
export function sealBrowserCodegenPolicy<T>(input: T): Readonly<{ record: T; canonical: string; sha256: string }> {
  const canonical = canonicalJson(input);
  if (Buffer.byteLength(canonical) > 256 * 1024) throw new Error("browser actor artifact: policy bound");
  const record = JSON.parse(canonical) as T;
  const freeze = (value: unknown): void => {
    if (!value || typeof value !== "object") return;
    for (const child of Object.values(value)) freeze(child);
    Object.freeze(value);
  };
  freeze(record);
  return Object.freeze({ record, canonical, sha256: createHash("sha256").update(canonical).digest("hex") });
}

/** 🧭️ Captures the fixed build-host policy inputs independently of caller roots and scratch evidence. */
function captureBrowserCodegenPolicyInputs(runtime: BrowserActorRuntimeSnapshot, check: () => void) {
  const admission = { remaining: browserActorMaximumBytes };
  const physicalInputs: BrowserActorPhysicalInputV1[] = [...runtime.values()].map(value=>({...value.row,path:value.path}));
  const read = (path: string, logicalPath: string) => {const bytes=readStableBuildFile(path,16*1024*1024,admission,check);physicalInputs.push({logicalPath,path:resolve(path),sha256:createHash("sha256").update(bytes).digest("hex"),byteLength:bytes.byteLength});return bytes;};
  const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
  const lockBytes = read(join(browserActorRepoRoot, "bun.lock"),"toolchain/bun.lock");
  const lock = ts.parseConfigFileTextToJson("bun.lock", new TextDecoder("utf-8", { fatal: true }).decode(lockBytes));
  if (lock.error || !lock.config?.packages) throw new Error("browser actor artifact: invalid toolchain lock");
  const locked = (name: string, version: string) => {
    const row = lock.config.packages[name];
    if (!Array.isArray(row) || row[0] !== `${name}@${version}`) throw new Error("browser actor artifact: unqualified locked tool");
    return hash(canonicalJson(row));
  };
  const packageRoots = [
    { ...browserActorToolchain.packages[0], path: dirname(dirname((browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/jco/component")??browserActorRequireV1.resolve("@bytecodealliance/jco/component")))) },
    { ...browserActorToolchain.packages[1], path: dirname(dirname((browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/jco-transpile/component")??browserActorRequireV1.resolve("@bytecodealliance/jco-transpile/component")))) },
    { ...browserActorToolchain.packages[2], path: dirname(dirname(dirname((browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/preview2-shim/io")??browserActorRequireV1.resolve("@bytecodealliance/preview2-shim/io"))))) },
  ];
  const packages = packageRoots.map(({ name, version, path }) => {
    const bytes = read(join(path, "package.json"),name+"/package.json"), manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    if (manifest.name !== name || manifest.version !== version) throw new Error("browser actor artifact: unqualified tool manifest");
    return Object.freeze({ name, version, manifestSha256: hash(bytes), lockSha256: locked(name, version) });
  });
  const parserPath = (browserActorRequireV1.resolveAdmitted?.("typescript")??browserActorRequireV1.resolve("typescript"));
  const parserBytes = read(parserPath,"typescript/lib/typescript.js"), parserManifestBytes = read(join(dirname(parserPath), "../package.json"),"typescript/package.json");
  const parserManifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(parserManifestBytes));
  const parserTool = browserActorToolchain.packages[3];
  if (parserManifest.name !== parserTool.name || parserManifest.version !== parserTool.version || ts.version !== parserTool.version) throw new Error("browser actor artifact: unqualified parser");
  const parser = { ...parserTool, manifestSha256: hash(parserManifestBytes), lockRowSha256: locked(parserTool.name, parserTool.version), entry: { logicalPath: "typescript/lib/typescript.js", sha256: hash(parserBytes), byteLength: parserBytes.byteLength } };
  const normalizationDirectory = resolve(browserBundleDirectory, "../../../../🦑️repo/🔨️modules/📚️library/🧹️normalization");
  const normalizationOwners = readdirSync(normalizationDirectory, { withFileTypes: true }).filter((entry) => entry.isDirectory() && !entry.name.startsWith("🧪️")).map((entry) => entry.name).filter((owner) => { try { return lstatSync(join(normalizationDirectory, owner, "🟦️.ts")).isFile(); } catch { return false; } }).sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right)));
  const paths = [
    { logicalPath: "browser/📜️script.ts", path: fileURLToPath(import.meta.url) },
    { logicalPath: "browser/🧬️schema/🔣️.json", path: join(browserBundleDirectory, "🧬️schema/🔣️.json") },
    { logicalPath: "repo/execution/🟦️.ts", path: resolve(browserBundleDirectory, "../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧊️stable-file/🟦️.ts") },
    ...normalizationOwners.map((owner) => ({ logicalPath: `repo/normalization/${owner}/🟦️.ts`, path: join(normalizationDirectory, owner, "🟦️.ts") })),
  ];
  paths.push(
    { logicalPath: "browser/🧵️compiler-worker/📜️script.ts", path: resolve(browserBundleDirectory, "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️bun/📜️script.ts") },
    { logicalPath: "browser/🧵️compiler-worker/🧬️schema.json", path: resolve(browserBundleDirectory, "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️bun/🧬️schema/🔣️.json") },
    { logicalPath: "browser/🧵️compiler-worker/🟦️interface.ts", path: resolve(browserBundleDirectory, "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️.ts") }
  );
  const firstParty = [...runtime.values()].map(value => value.row);
  for (const { logicalPath, path } of paths) {
    const bytes = read(path,logicalPath);
    firstParty.push(Object.freeze({ logicalPath, sha256: hash(bytes), byteLength: bytes.byteLength }));
  }
  firstParty.sort((left, right) => left.logicalPath < right.logicalPath ? -1 : left.logicalPath > right.logicalPath ? 1 : 0);
  return Object.freeze({ packages: Object.freeze(packages), parser: Object.freeze(parser), firstParty: Object.freeze(firstParty), physicalInputs:Object.freeze(physicalInputs) });
}

/** 🧵️ Transfers immutable compiler inputs while polling the caller's original cancellation port. */
async function ownedBrowserBundleWorker(request: Parameters<typeof bundleVirtualJavaScript>[0], check: () => void, invocation: ScriptInvocation, compiler:CompilerAdmissionControl, onLine?: (line: string) => void) {
  requireIssuedResourceControlInvocationV1(compiler,invocation);check(); const controller = new AbortController(), timer = setInterval(() => { try { check(); } catch (error) { controller.abort(error); } }, 20);
  try { const result = await bundleVirtualJavaScript(request, { workspace: retainedActorCapturedWorkerV1?readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot:browserActorRepoRoot, invocation, control:compiler, signal: controller.signal, onLine, ...(retainedActorCapturedWorkerV1?{capturedWorker:true}:{}) }); check(); return result; }
  finally { clearInterval(timer); }
}

/** 📚️ Supplies bounded captured JS to Bun and proves every metafile input was captured exactly once. */
export async function captureBrowserCodegenSources(entrypoint: string, roots: readonly Readonly<{ name: string; path: string }>[], check: () => void, invocation: ScriptInvocation, compiler:CompilerAdmissionControl, captured?: (path: string) => void): Promise<Readonly<{ source: string; inputs: readonly BrowserCodegenSourceDigest[]; physicalInputs:readonly BrowserActorPhysicalInputV1[] }>> {
  check();
  const result = await ownedBrowserBundleWorker({ version: 1, kind: "snapshot", mode: readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode, entrypoint, roots, observe: captured !== undefined }, check, invocation, compiler, captured ? line => { if (line.startsWith("[bun-worker] captured ")) captured(JSON.parse(line.slice("[bun-worker] captured ".length))); } : undefined);
  return Object.freeze({ source: result.source, inputs: Object.freeze(result.inputs), physicalInputs: Object.freeze(result.physicalInputs) });
}

/** 🎯️ Closes the public browser compiler entry with its two component cores in one private build directory. */
export async function buildBrowserCodegenModule(evidence: string, check: () => void, invocation: ScriptInvocation, phase:CompilerAdmissionControl): Promise<Readonly<{ path: string; sha256: string; byteLength: number; inputs: readonly BrowserCodegenSourceDigest[]; cores: readonly BrowserCodegenSourceDigest[]; physicalInputs:readonly BrowserActorPhysicalInputV1[] }>> {
  check();
  const entrypoint = (browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/jco/component")??browserActorRequireV1.resolve("@bytecodealliance/jco/component"));
  const vendor = (browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/jco-transpile/component")??browserActorRequireV1.resolve("@bytecodealliance/jco-transpile/component"));
  const shim = dirname(dirname((browserActorRequireV1.resolveAdmitted?.("@bytecodealliance/preview2-shim/io")??browserActorRequireV1.resolve("@bytecodealliance/preview2-shim/io"))));
  const packageBytes = readStableBuildFile(join(dirname(entrypoint), "../package.json"), 64 * 1024, { remaining: 64 * 1024 }, check);
  if (JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(packageBytes)).version !== browserActorToolchain.packages[0].version) throw new Error("browser actor artifact: unqualified JCO version");
  const { source, inputs, physicalInputs } = await captureBrowserCodegenSources(entrypoint, [
    { name: "@bytecodealliance/jco/dist", path: dirname(entrypoint) },
    { name: "@bytecodealliance/jco-transpile/vendor", path: dirname(vendor) },
    { name: "@bytecodealliance/preview2-shim/dist/browser", path: join(shim, "browser") },
  ], check, invocation, phase);
  writeFileSync(join(evidence, "compiler-sources.json"), JSON.stringify(inputs), { mode: 0o600 });
  if (Buffer.byteLength(source) > 8 * 1024 * 1024) throw new Error("browser actor artifact: compiler closure bound");
  const admission = { remaining: browserActorMaximumBytes - Buffer.byteLength(source) };
  const cores = ["js-component-bindgen-component.core.wasm", "js-component-bindgen-component.core2.wasm"].map(name => ({ name, bytes: readStableBuildFile(join(dirname(vendor), name), browserActorMaximumBytes, admission, check) }));
  const closed = closeBrowserCodegenModule(source, cores);
  const path = join(evidence, "compiler.mjs");
  writeFileSync(path, closed, { mode: 0o600 });
  return Object.freeze({ path, sha256: createHash("sha256").update(closed).digest("hex"), byteLength: Buffer.byteLength(closed), inputs, physicalInputs:Object.freeze([{logicalPath:"@bytecodealliance/jco/qualification-package.json",path:resolve(dirname(entrypoint),"../package.json"),sha256:createHash("sha256").update(packageBytes).digest("hex"),byteLength:packageBytes.byteLength},...physicalInputs,...cores.map(core=>({logicalPath:"@bytecodealliance/jco-transpile/vendor/"+core.name,path:resolve(dirname(vendor),core.name),sha256:createHash("sha256").update(core.bytes).digest("hex"),byteLength:core.bytes.byteLength}))]), cores: Object.freeze(cores.map(core => Object.freeze({ logicalPath: "@bytecodealliance/jco-transpile/vendor/" + core.name, sha256: createHash("sha256").update(core.bytes).digest("hex"), byteLength: core.bytes.byteLength }))) });
}

export type BrowserActorProducerInputsV1 = Readonly<{policyCanonical:string;policySha256:string;runtime:Readonly<{path:string;sha256:string;byteLength:number}>;compiler:Readonly<{path:string;sha256:string;byteLength:number}>;inputs:readonly BrowserActorPhysicalInputV1[]}>;

async function qualifyBrowserCodegenRuntime(directory:string,invocation:ScriptInvocation,phase:CompilerAdmissionControl,control:BrowserActorBuildControl){
  const progress={cancelled:()=>{phase.signal.throwIfAborted();return control.cancelled?.()??false;},progress:(completed:number,total:number)=>control.progress?.("policy",completed,total)};
  if(process.versions.bun!==undefined){
    if(process.versions.bun!=="1.4.2")throw Error("browser actor artifact: unqualified build runtime");
    return exactExecutableFingerprint(realpathSync(process.execPath),progress);
  }
  const route=routeRegisteredCommandV1("bun",[],browserActorRepoRoot);
  if(route.tool!=="bun"||route.arguments.length!==0)throw Error("browser actor artifact: registered Bun executable required");
  const executable=exactExecutableFingerprint(realpathSync(route.command),progress);
  const version=await withIssuedResourceOperationV1(phase,()=>withScriptInvocationSignalV1(invocation,phase.signal,actual=>captureOwnedProcess(executable.path,["--version"],{
    invocation:actual,cwd:browserActorRepoRoot,env:browserCodegenEnvironment(directory),budgetMs:0,deadline:phase,maxOutputBytes:4096,stdoutPath:join(directory,"runtime.stdout"),stderrPath:join(directory,"runtime.stderr"),
  })));
  phase.signal.throwIfAborted();
  if(version.status!==0||version.stdout.trim()!=="1.4.2"||canonicalJson(exactExecutableFingerprint(executable.path,progress))!==canonicalJson(executable))throw Error("browser actor artifact: unqualified build runtime");
  return executable;
}

function browserCodegenEnvironment(directory:string):Record<string,string>{
  const environment:Record<string,string>={LANG:"C",LC_ALL:"C",TZ:"UTC",NO_COLOR:"1",TMPDIR:directory,TMP:directory,TEMP:directory};
  if(process.platform==="win32"&&process.env.SystemRoot)environment.SystemRoot=process.env.SystemRoot;
  return environment;
}

function observedBrowserCodegenPolicy(executable:{sha256:string;byteLength:number},compiler:Awaited<ReturnType<typeof buildBrowserCodegenModule>>,inputs:Omit<ReturnType<typeof captureBrowserCodegenPolicyInputs>,"physicalInputs">){
  return sealBrowserCodegenPolicy({schema:"semio.os.browser-codegen-policy.v1",revision:1,runtime:{kind:"bun",version:"1.4.2",executable:{sha256:executable.sha256,byteLength:executable.byteLength}},compiler:{module:{sha256:compiler.sha256,byteLength:compiler.byteLength},inputs:compiler.inputs,cores:compiler.cores},...inputs,options:{jco:browserActorToolchain.packages[0].version,entrypoint:"@bytecodealliance/jco/component",target:"browser",format:"esm",name:"browser-actor",instantiation:"async",asyncMode:"jspi",nodejsCompat:false,base64Cutoff:0,importInterfaces:browserActorInterfaces,asyncImports:browserActorAsyncImports}});
}

/** 🔬️ Verifies surviving original compiler/policy evidence against the complete current factory-owned input roster. */
export async function verifyBrowserActorProducerInputsV1(observation:BrowserActorProducerInputsV1,invocation:ScriptInvocation,phase:CompilerAdmissionControl,control:BrowserActorBuildControl={}):Promise<Readonly<{inputs:readonly BrowserActorPhysicalInputV1[];importInterfaces:readonly string[]}>>{
  requireIssuedResourceControlInvocationV1(phase,invocation);const check=()=>{phase.signal.throwIfAborted();if(control.cancelled?.())throw new Error("browser actor producer: cancelled");},denied=():never=>{throw new Error("browser actor producer: original input evidence differs from current owned factory");};
  check();const [admit,admitPolicy]=await Promise.all([browserBundleValidator("BrowserActorProducerInputsV1"),browserBundleValidator("CodegenPolicyV1")]);if(!admit(observation))denied();
  const originalPolicy=JSON.parse(observation.policyCanonical);if(!admitPolicy(originalPolicy)||canonicalJson(originalPolicy)!==observation.policyCanonical||createHash("sha256").update(observation.policyCanonical).digest("hex")!==observation.policySha256)denied();
  const originalCompiler=readStableBuildFile(observation.compiler.path,browserActorMaximumBytes,{remaining:browserActorMaximumBytes},check);if(originalCompiler.byteLength!==observation.compiler.byteLength||createHash("sha256").update(originalCompiler).digest("hex")!==observation.compiler.sha256)denied();
  const managerPath=join(browserActorRepoRoot,"package.json"),manager=readStableBuildFile(managerPath,1024*1024,{remaining:1024*1024},check);if(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(manager)).packageManager!=="bun@1.4.2")denied();
  const runtime=captureBrowserActorRuntime(browserBundleDirectory,check),{physicalInputs,...policyInputs}=captureBrowserCodegenPolicyInputs(runtime,check),scratchRoot=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(scratchRoot,{recursive:true});const scratch=mkdtempSync(join(scratchRoot,"browser-producer-verification-"));
  try{const executable=await qualifyBrowserCodegenRuntime(scratch,invocation,phase,control);if(canonicalJson(executable)!==canonicalJson(observation.runtime))denied();
    control.progress?.("closure",0,1);const compiler=await buildBrowserCodegenModule(scratch,check,invocation,phase),current=observedBrowserCodegenPolicy(executable,compiler,policyInputs),inputs=[{logicalPath:"toolchain/package.json",path:managerPath,sha256:createHash("sha256").update(manager).digest("hex"),byteLength:manager.byteLength},...physicalInputs,...compiler.physicalInputs];
    const ordered=(rows:readonly BrowserActorPhysicalInputV1[])=>rows.map(row=>({...row,path:resolve(row.path)})).sort((a,b)=>a.logicalPath.localeCompare(b.logicalPath)),keys=new Set(observation.inputs.map(row=>row.logicalPath));if(keys.size!==observation.inputs.length||canonicalJson(ordered(inputs))!==canonicalJson(ordered(observation.inputs))||current.canonical!==observation.policyCanonical||compiler.sha256!==observation.compiler.sha256||compiler.byteLength!==observation.compiler.byteLength)denied();
    for(const row of observation.inputs){const bytes=readStableBuildFile(row.path,browserActorMaximumBytes,{remaining:browserActorMaximumBytes},check);if(bytes.byteLength!==row.byteLength||createHash("sha256").update(bytes).digest("hex")!==row.sha256)denied();}if(createHash("sha256").update(readFileSync(observation.compiler.path)).digest("hex")!==observation.compiler.sha256)denied();check();control.progress?.("closure",1,1);return Object.freeze({inputs:Object.freeze(inputs),importInterfaces:browserActorInterfaces});
  }finally{rmSync(scratch,{recursive:true,force:true});}
}

/** 🏗️ Derives closed actor bytes without caller-selected paths or compiler authority. */
export async function buildClosedBrowserActorArtifactV1(component: Uint8Array, invocation: ScriptInvocation, phase:CompilerAdmissionControl, control: BrowserActorBuildControl = {}): Promise<ClosedBrowserActorArtifactV1> {
  requireIssuedResourceControlInvocationV1(phase,invocation);if (!control || typeof control !== "object" || Array.isArray(control) || ![Object.prototype, null].includes(Object.getPrototypeOf(control)) || !Reflect.ownKeys(control).every(key => {
    const field = Object.getOwnPropertyDescriptor(control, key)!;
    return (key === "cancelled" || key === "progress") && "value" in field && (field.value === undefined || typeof field.value === "function");
  })) throw new Error("browser actor artifact: invalid build control");
  return buildClosedBrowserActorArtifactOwned(component, invocation, phase, Object.freeze({ cancelled: control.cancelled, progress: control.progress }));
}

/** 🗝️ Retains the one build owner; only in-module laws may retain diagnostic scratch. */
export async function buildClosedBrowserActorArtifactOwned(component: Uint8Array, invocation: ScriptInvocation, phase:CompilerAdmissionControl, control: BrowserActorBuildControl, evidenceRoot?: string): Promise<ClosedBrowserActorArtifactV1> {
  requireIssuedResourceControlInvocationV1(phase,invocation);const check = () => { phase.signal.throwIfAborted();if (control.cancelled?.()) throw new Error("browser actor artifact: cancelled"); };
  check();
  if (browserActorBuildOccupied) throw new Error("browser actor artifact: build capacity");
  browserActorBuildOccupied = true;
  let snapshot: Uint8Array | undefined, evidence: string | undefined;
  try {
    const packageManagerPath=join(browserActorRepoRoot,"package.json"),packageManagerBytes=readStableBuildFile(packageManagerPath,1024*1024,{remaining:1024*1024},check);
    if (JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(packageManagerBytes)).packageManager !== "bun@1.4.2") throw new Error("browser actor artifact: unqualified build runtime");
    if (!(component instanceof Uint8Array) || component.byteLength < 8 || component.byteLength > browserActorMaximumBytes || ![0, 97, 115, 109, 13, 0, 1, 0].every((value, index) => component[index] === value)) throw new Error("browser actor artifact: component header or byte bound");
    snapshot = Uint8Array.from(component);
    const componentByteLength=snapshot.byteLength;
    const actorRuntime = captureBrowserActorRuntime(browserBundleDirectory, check);
    const componentSha256 = createHash("sha256").update(snapshot).digest("hex");
    control.progress?.("snapshot", snapshot.byteLength, snapshot.byteLength);
    check();
    const imports = browserActorImportAdmissionV1(snapshot);
    if (imports.refused.length > 0) throw new Error(`browser actor artifact: unsupported import interface ${imports.refused.join(", ")}`);
    const {physicalInputs: policyPhysicalInputs,...policyInputs} = captureBrowserCodegenPolicyInputs(actorRuntime, check);
    const scratchRoot = evidenceRoot ?? process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();
    mkdirSync(scratchRoot, { recursive: true });
    evidence = mkdtempSync(join(scratchRoot, "browser-actor-codegen-"));
    const componentPath = join(evidence, "component.wasm");
    writeFileSync(componentPath, snapshot, { mode: 0o600 });
    const configPath = join(evidence, "codegen.bunfig.toml");
    writeFileSync(configPath, "", { mode: 0o600 });
    const executable=await qualifyBrowserCodegenRuntime(evidence,invocation,phase,control);
    const environment=browserCodegenEnvironment(evidence);
    control.progress?.("codegen", 0, snapshot.byteLength);
    check();
    const compiler = await buildBrowserCodegenModule(evidence, check, invocation,phase);
    const policy = observedBrowserCodegenPolicy(executable,compiler,policyInputs);
    writeFileSync(join(evidence, "codegen-policy.json"), policy.canonical, { mode: 0o600 });
    check();
    const codegenDirectory=evidence;
    const generated = await withIssuedResourceOperationV1(phase,()=>withScriptInvocationSignalV1(invocation,phase.signal,actual=>captureOwnedProcess(executable.path, ["--no-install", "--no-env-file", "--conditions=browser", "--config=" + configPath, "--eval", `
      import assert from "node:assert/strict";
      import { closeSync, fstatSync, lstatSync, openSync, readSync, writeFileSync } from "node:fs";
      import { createHash } from "node:crypto";
      import { join } from "node:path";
      assert.equal(process.versions.bun, "1.4.2", "browser actor artifact: unqualified codegen runtime");
      assert(["NODE_OPTIONS", "NODE_PATH", "BUN_OPTIONS", "BUN_PRELOAD", "PATH"].every(name => process.env[name] === undefined), "browser actor artifact: ambient codegen environment");
      const [componentPath, outputRoot, importsJson, asyncJson, maximum, compilerPath, compilerHash, compilerLength, componentHash, componentLength] = process.argv.slice(1);
      const readCaptured = ${readStableBuildFile.toString()};
      const capture = (path, hash, length) => {
        const bytes = readCaptured(path, Number(maximum), { remaining: Number(maximum) }, () => {});
        assert.equal(bytes.byteLength, Number(length), "browser actor artifact: captured input identity");
        assert.equal(createHash("sha256").update(bytes).digest("hex"), hash, "browser actor artifact: captured input identity");
        return bytes;
      };
      const compilerBytes = capture(compilerPath, compilerHash, compilerLength);
      const componentBytes = capture(componentPath, componentHash, componentLength);
      const compilerUrl = URL.createObjectURL(new Blob([compilerBytes], { type: "text/javascript" }));
      let generate;
      try { ({ generate } = await import(compilerUrl)); }
      finally { URL.revokeObjectURL(compilerUrl); compilerBytes.fill(0); }
      const version = ${JSON.stringify(browserActorToolchain.packages[0].version)};
      const admitted = JSON.parse(importsJson), asyncImports = JSON.parse(asyncJson);
      const output = await generate(componentBytes, { name: "browser-actor", instantiation: { tag: "async" }, noNodejsCompat: true, base64Cutoff: 0, map: admitted.map(name => [name, name]), asyncMode: { tag: "jspi", val: { imports: asyncImports, exports: [] } }, noTypescript: false, tlaCompat: false, validLiftingOptimization: false, tracing: false, noNamespacedExports: false, multiMemory: false, bindgenEnableWasmExnref: false, strict: false, asmjs: false });
      componentBytes.fill(0);
      const result = { imports: output.imports, files: Object.fromEntries(output.files) };
      assert(Array.isArray(result.imports) && new Set(result.imports).size === result.imports.length && result.imports.every(name => admitted.includes(name)), "browser actor artifact: unsupported import interface");
      const files = Object.entries(result.files).filter(([name]) => !name.endsWith(".d.ts"));
      assert(files.length >= 2 && files.length <= 65 && files.filter(([name]) => name === "browser-actor.js").length === 1, "browser actor artifact: generated file count");
      let total = 0;
      for (const [name, bytes] of files) {
        assert(name === "browser-actor.js" || /^browser-actor\\.core\\d*\\.wasm$/.test(name), "browser actor artifact: generated file path");
        assert(bytes instanceof Uint8Array && bytes.byteLength <= (name.endsWith(".js") ? 8 * 1024 * 1024 : Number(maximum)), "browser actor artifact: generated file bound");
        total += bytes.byteLength;
        assert(total <= Number(maximum), "browser actor artifact: generated byte bound");
        writeFileSync(join(outputRoot, name), bytes, { mode: 0o600 });
      }
      process.stdout.write(JSON.stringify({ version, runtime: "bun@" + process.versions.bun, importInterfaces: result.imports.sort(), files: files.map(([name]) => name).sort() }));
    `, componentPath, codegenDirectory, JSON.stringify(browserActorInterfaces), JSON.stringify(browserActorAsyncImports), String(browserActorMaximumBytes), compiler.path, compiler.sha256, String(compiler.byteLength), componentSha256, String(componentByteLength)], { invocation:actual, cwd: browserActorRepoRoot, env: environment, budgetMs: 0, deadline: phase, maxOutputBytes: 64 * 1024, stdoutPath: join(codegenDirectory, "codegen.stdout.json"), stderrPath: join(codegenDirectory, "codegen.stderr") })));
    check();
    if (canonicalJson(exactExecutableFingerprint(executable.path, { cancelled: control.cancelled })) !== canonicalJson(executable)) throw new Error("browser actor artifact: build runtime changed");
    if (generated.status !== 0) throw new Error(`browser actor artifact: codegen ${generated.reason}: ${generated.stderr.slice(0, 4096)}`);
    const manifest = parseBrowserActorCodegenManifest(JSON.parse(generated.stdout));
    if (canonicalJson(manifest.importInterfaces) !== canonicalJson(imports.admitted)) throw new Error("browser actor artifact: import admission differs from codegen");
    control.progress?.("codegen", snapshot.byteLength, snapshot.byteLength);
    const admission = { remaining: browserActorMaximumBytes };
    const evidenceDirectory = evidence;
    const read = (name: string, maximum: number): Uint8Array => readStableBuildFile(join(evidenceDirectory, name), maximum, admission, check);
    const source = new TextDecoder("utf-8", { fatal: true }).decode(read("browser-actor.js", 8 * 1024 * 1024));
    const cores = manifest.files.filter(name => name.endsWith(".wasm")).map(name => ({ name, bytes: read(name, browserActorMaximumBytes) }));
    const output = await closedBrowserActorBundleFromRuntime(source, cores, { importInterfaces: manifest.importInterfaces, cancelled: control.cancelled, progress: (completed, total) => control.progress?.("closure", completed, total) }, actorRuntime, invocation,phase);
    check();
    const byteLength = Buffer.byteLength(output);
    if (byteLength > browserActorMaximumBytes) throw new Error("browser actor artifact: closed byte bound");
    const bytes = new TextEncoder().encode(output);
    const sha256 = createHash("sha256").update(bytes).digest("hex");
    control.progress?.("hash", byteLength, byteLength);
    check();
    const compilerSnapshot=readStableBuildFile(compiler.path,browserActorMaximumBytes,{remaining:browserActorMaximumBytes},check);
    if(compilerSnapshot.byteLength!==compiler.byteLength||createHash("sha256").update(compilerSnapshot).digest("hex")!==compiler.sha256)throw new Error("browser actor artifact: retained compiler changed");
    return Object.freeze({ schema: "semio.os.closed-browser-actor.v1", codegenPolicy: "semio.os.browser-jco-1.39.0-jspi.v1", policySha256: policy.sha256, policyCanonical: policy.canonical, componentSha256, sha256, byteLength, importInterfaces: Object.freeze([...manifest.importInterfaces]), bytes, producer:Object.freeze({runtime:Object.freeze({path:executable.path,sha256:executable.sha256,byteLength:executable.byteLength}),inputs:Object.freeze([{logicalPath:"toolchain/package.json",path:packageManagerPath,sha256:createHash("sha256").update(packageManagerBytes).digest("hex"),byteLength:packageManagerBytes.byteLength},...policyPhysicalInputs,...compiler.physicalInputs]),compiler:Object.freeze({bytes:compilerSnapshot,sha256:compiler.sha256,byteLength:compiler.byteLength})}) });
  } finally {
    snapshot?.fill(0);
    try { if (evidenceRoot === undefined && evidence !== undefined) rmSync(evidence, { recursive: true, force: true, maxRetries: 3 }); }
    finally { browserActorBuildOccupied = false; }
  }
}

/** 🪂️ Requires actual generated suspension wrappers for every used blocking Preview2 operation. */
function validateWasiSuspension(source: string): void {
  const parsed = ts.createSourceFile("actor-input.js", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const functions = new Map<string, string>(), asynchronous = new Map<string, boolean>();
  const declarations = new Map<string, ts.VariableDeclaration[]>(), rebound = new Set<string>(), coreBindings = new Set<string>();
  const denied = (): never => { throw new Error("browser actor bundle: blocking WASI import requires JSPI suspension"); };
  const lowerBinding = (node: ts.Expression | undefined): string | undefined => {
    if (!node || !ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression) || !ts.isIdentifier(node.expression.expression) || !["_lowerImport", "_lowerImportBackwardsCompat"].includes(node.expression.expression.text) || node.expression.name.text !== "bind" || node.arguments.length !== 2 || node.arguments[0]?.kind !== ts.SyntaxKind.NullKeyword || !node.arguments[1] || !ts.isObjectLiteralExpression(node.arguments[1])) return;
    const bindings = node.arguments[1].properties.filter(property => ts.isPropertyAssignment(property) && (ts.isIdentifier(property.name) || ts.isStringLiteral(property.name)) && property.name.text === "importFn");
    const binding = bindings[0];
    if (bindings.length !== 1 || !binding || !ts.isPropertyAssignment(binding) || !ts.isIdentifier(binding.initializer)) return;
    return binding.initializer.text;
  };
  const suspendingBinding = (node: ts.Expression | undefined): string | undefined => {
    if (!node || !ts.isCallExpression(node) || !ts.isIdentifier(node.expression) || node.expression.text !== "_suspendingImport" || node.arguments.length !== 2 || !node.arguments[0] || !ts.isNumericLiteral(node.arguments[0])) return;
    return lowerBinding(node.arguments[1]);
  };
  const coreImportsExpression = (node: ts.Expression): ts.ObjectLiteralExpression | undefined => {
    let current = node;
    while (ts.isParenthesizedExpression(current) || (ts.isBinaryExpression(current) && current.operatorToken.kind === ts.SyntaxKind.CommaToken)) current = ts.isParenthesizedExpression(current) ? current.expression : current.right;
    return ts.isObjectLiteralExpression(current) ? current : undefined;
  };
  const coreImports = (node: ts.ObjectLiteralExpression): void => {
    for (const property of node.properties) {
      if (!ts.isPropertyAssignment(property)) continue;
      if (ts.isIdentifier(property.initializer)) coreBindings.add(property.initializer.text);
      else if (ts.isObjectLiteralExpression(property.initializer)) coreImports(property.initializer);
    }
  };
  const visit = (node: ts.Node): void => {
    if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name)) {
      const entries = declarations.get(node.name.text) ?? [];
      entries.push(node);
      declarations.set(node.name.text, entries);
    }
    if (ts.isBinaryExpression(node) && node.operatorToken.kind >= ts.SyntaxKind.FirstAssignment && node.operatorToken.kind <= ts.SyntaxKind.LastAssignment) {
      if (ts.isIdentifier(node.left)) rebound.add(node.left.text);
      if (ts.isPropertyAccessExpression(node.left) && ts.isIdentifier(node.left.expression)) {
        const name = node.left.expression.text;
        if (node.left.name.text === "fnName" && ts.isStringLiteral(node.right)) {
          if (functions.has(name)) denied();
          functions.set(name, node.right.text);
        }
        if (node.left.name.text === "manuallyAsync") {
          if (asynchronous.has(name) || node.operatorToken.kind !== ts.SyntaxKind.EqualsToken) denied();
          asynchronous.set(name, node.right.kind === ts.SyntaxKind.TrueKeyword);
        }
      }
    }
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "instantiateCore" && node.arguments[1]) {
      const imports = coreImportsExpression(node.arguments[1]);
      if (imports) coreImports(imports);
    }
    ts.forEachChild(node, visit);
  };
  visit(parsed);
  for (const [name, operation] of functions) {
    if (!/^wasi:io\/(?:poll|streams)@[0-9]+\.[0-9]+\.[0-9]+#(?:poll|block|blockingRead|blockingSkip|blockingFlush|blockingWriteAndFlush|blockingWriteZeroesAndFlush|blockingSplice)$/.test(operation)) continue;
    if (!asynchronous.get(name) || rebound.has(name) || declarations.get(name)?.length !== 1) denied();
    const wrappers: string[] = [];
    for (const [binding, entries] of declarations) for (const entry of entries) {
      const value = entry.initializer;
      if (!value || !ts.isConditionalExpression(value) || !ts.isPropertyAccessExpression(value.condition) || !ts.isIdentifier(value.condition.expression) || value.condition.expression.text !== name || value.condition.name.text !== "manuallyAsync") continue;
      if (!ts.isNewExpression(value.whenTrue) || value.whenTrue.expression.getText(parsed) !== "WebAssembly.Suspending" || value.whenTrue.arguments?.length !== 1 || suspendingBinding(value.whenTrue.arguments[0]) !== name || lowerBinding(value.whenFalse) !== name || entries.length !== 1 || rebound.has(binding)) denied();
      wrappers.push(binding);
    }
    if (wrappers.length !== 1 || !wrappers[0] || !coreBindings.has(wrappers[0])) denied();
  }
}

/** 🪝️ Refuses an async `task.return` bound to direct params when its result cannot be flattened and must arrive by pointer. */
export function validateAsyncTaskReturnLift(source: string): number {
  const parsed = ts.createSourceFile("actor-input.js", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const denied = (): never => { throw new Error("browser actor bundle: unflattenable async result requires an indirect task.return"); };
  const property = (node: ts.ObjectLiteralExpression, key: string): ts.Expression | undefined => {
    const found = node.properties.filter(entry => ts.isPropertyAssignment(entry) && (ts.isIdentifier(entry.name) || ts.isStringLiteral(entry.name)) && entry.name.text === key);
    const entry = found[0];
    return found.length === 1 && entry && ts.isPropertyAssignment(entry) ? entry.initializer : undefined;
  };
  const unflattenable = (node: ts.Expression): boolean => {
    if (!ts.isCallExpression(node) || !ts.isIdentifier(node.expression) || !node.expression.text.startsWith("_liftFlat") || node.arguments.length !== 1 || !node.arguments[0] || !ts.isObjectLiteralExpression(node.arguments[0])) return false;
    const flatCount = property(node.arguments[0], "variantFlatCount");
    return flatCount !== undefined && (flatCount.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(flatCount) && flatCount.text === "undefined"));
  };
  let bindings = 0;
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression) && ts.isIdentifier(node.expression.expression) && node.expression.expression.text === "taskReturn" && node.expression.name.text === "bind" && node.arguments.length === 2 && node.arguments[0]?.kind === ts.SyntaxKind.NullKeyword && node.arguments[1] && ts.isObjectLiteralExpression(node.arguments[1])) {
      bindings += 1;
      const direct = property(node.arguments[1], "useDirectParams"), lifts = property(node.arguments[1], "liftFns");
      if (direct === undefined || ![ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.FalseKeyword].includes(direct.kind) || lifts === undefined || !ts.isArrayLiteralExpression(lifts)) return denied();
      if (direct.kind === ts.SyntaxKind.TrueKeyword && lifts.elements.some(unflattenable)) denied();
    }
    ts.forEachChild(node, visit);
  };
  visit(parsed);
  return bindings;
}

/** 🎭️ Builds one closed actor module with fresh first-party host state and an explicit owner. */
export async function closedBrowserActorBundle(source: string, cores: readonly BrowserComponentCore[], invocation: ScriptInvocation, compiler:CompilerAdmissionControl, control: BrowserComponentFactoryControl = {}): Promise<string> {
  requireIssuedResourceControlInvocationV1(compiler,invocation);const check = () => { compiler.signal.throwIfAborted();if (control.cancelled?.()) throw new Error("browser actor bundle: cancelled"); };
  return closedBrowserActorBundleFromRuntime(source, cores, control, captureBrowserActorRuntime(browserBundleDirectory, check), invocation,compiler);
}

/** 🎬️ Closes the generated actor over exact retained runtime modules without reopening source paths. */
export async function closedBrowserActorBundleFromRuntime(source: string, cores: readonly BrowserComponentCore[], control: BrowserComponentFactoryControl, runtime: BrowserActorRuntimeSnapshot, invocation: ScriptInvocation, compiler:CompilerAdmissionControl): Promise<string> {
  requireIssuedResourceControlInvocationV1(compiler,invocation);const names = control.importInterfaces ?? [];
  const known = { "semio:framework/pure@1.0.0": "pure", "semio:framework/host-async@1.0.0": "hostAsync" };
  if (names.some(name => !Object.hasOwn(known, name) && !browserWasiInterfaces.includes(name))) throw new Error("browser actor bundle: unsupported import interface");
  const wasiRequired = names.some(name => browserWasiInterfaces.includes(name));
  if (wasiRequired) validateWasiSuspension(source);
  validateAsyncTaskReturnLift(source);
  const component = await closedBrowserComponentFactory(source, cores, control);
  const imports = names.map(name => `${JSON.stringify(name)}: ${browserWasiInterfaces.includes(name) ? `wasi.imports[${JSON.stringify(name)}]` : `host.${known[name as keyof typeof known]}`}`).join(",");
  const contents = browserActorModuleSource(component, imports, wasiRequired);
  if (control.cancelled?.()) throw new Error("browser actor bundle: cancelled");
  const result = await ownedBrowserBundleWorker({ version: 1, kind: "actor", mode: readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode, contents, runtime: { host: new TextDecoder().decode(runtime.get("host")!.bytes), wasi: new TextDecoder().decode(runtime.get("wasi")!.bytes) } }, () => { if (control.cancelled?.()) throw new Error("browser actor bundle: cancelled"); }, invocation,compiler);
  if (result.loadedRuntime !== 2) throw new Error("browser actor bundle: runtime snapshot coverage");
  const output = result.source;
  const parsed = ts.createSourceFile("actor.js", output, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  if ((parsed as unknown as { parseDiagnostics: unknown[] }).parseDiagnostics.length) throw new Error("browser actor bundle: invalid output");
  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node) || (ts.isExportDeclaration(node) && node.moduleSpecifier) || (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) || (ts.isMetaProperty(node) && node.keywordToken === ts.SyntaxKind.ImportKeyword)) throw new Error("browser actor bundle: open module graph");
    ts.forEachChild(node, visit);
  };
  visit(parsed);
  return output;
}

/** 🧳️ Closes a JCO instantiation function over exact immutable core bytes, preserving per-call guest state. */
export async function closedBrowserComponentFactory(source: string, cores: readonly BrowserComponentCore[], control: BrowserComponentFactoryControl = {}): Promise<string> {
  const check = () => { if (control.cancelled?.()) throw new Error("browser component factory: cancelled"); };
  check();
  if (Buffer.byteLength(source) > 8 * 1024 * 1024 || cores.length < 1 || cores.length > 64) throw new Error("browser component factory: source/core bound");
  const parsed = ts.createSourceFile("component.js", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  if ((parsed as unknown as { parseDiagnostics: unknown[] }).parseDiagnostics.length) throw new Error("browser component factory: invalid source");
  let factory: ts.FunctionDeclaration | undefined;
  for (const statement of parsed.statements) {
    if (ts.isExpressionStatement(statement) && ts.isStringLiteral(statement.expression) && statement.expression.text === "use components") continue;
    if (ts.isEmptyStatement(statement)) continue;
    if (ts.isFunctionDeclaration(statement) && statement.name?.text === "instantiate" && !factory) { factory = statement; continue; }
    if (ts.isVariableStatement(statement) && statement.declarationList.declarations.length === 1) {
      const declaration = statement.declarationList.declarations[0];
      if (declaration && ts.isIdentifier(declaration.name) && declaration.name.text === "_util" && declaration.initializer && ts.isObjectLiteralExpression(declaration.initializer) && declaration.initializer.properties.length === 0) continue;
    }
    throw new Error("browser component factory: unexpected top-level declaration");
  }
  if (!factory?.body || factory.parameters.length !== 3 || factory.parameters[0]?.name.getText(parsed) !== "getCoreModule" || factory.parameters[1]?.name.getText(parsed) !== "imports" || factory.parameters[2]?.name.getText(parsed) !== "instantiateCore") throw new Error("browser component factory: instantiation signature");
  if (factory.asteriskToken || factory.modifiers?.some(modifier => ![ts.SyntaxKind.ExportKeyword, ts.SyntaxKind.AsyncKeyword].includes(modifier.kind))) throw new Error("browser component factory: instantiation modifier");
  const modifier = factory.modifiers?.some(modifier => modifier.kind === ts.SyntaxKind.AsyncKeyword) ? "async " : "";
  const edits: { start: number; end: number }[] = [];
  for (const statement of factory.body.statements) {
    if (ts.isVariableStatement(statement) && statement.declarationList.declarations.length === 1 && statement.declarationList.declarations[0]?.name.getText(parsed) === "fetchCompile") {
      const initializer = statement.declarationList.declarations[0]?.initializer;
      if (!initializer || initializer.getText(parsed).replaceAll(/\s+/g, "") !== "url=>fetch(url).then(WebAssembly.compileStreaming)") throw new Error("browser component factory: unrecognized fetch fallback");
      edits.push({ start: statement.getStart(parsed), end: statement.end });
    }
    if (ts.isIfStatement(statement) && statement.expression.getText(parsed) === "!getCoreModule") {
      const body = statement.thenStatement;
      if (statement.elseStatement || !ts.isExpressionStatement(body) || !ts.isBinaryExpression(body.expression) || body.expression.left.getText(parsed) !== "getCoreModule" || body.expression.operatorToken.kind !== ts.SyntaxKind.EqualsToken || !ts.isArrowFunction(body.expression.right) || !body.expression.right.body.getText(parsed).startsWith("fetchCompile(new URL(")) throw new Error("browser component factory: unrecognized module fallback");
      edits.push({ start: statement.getStart(parsed), end: statement.end });
    }
  }
  if (edits.length !== 2) throw new Error("browser component factory: missing explicit resolver boundary");
  let body = source.slice(factory.body.getStart(parsed), factory.body.end);
  for (const edit of edits.sort((a, b) => b.start - a.start)) body = body.slice(0, edit.start - factory.body.getStart(parsed)) + body.slice(edit.end - factory.body.getStart(parsed));
  const closed = ts.createSourceFile("closed.js", `${modifier}function instantiate(getCoreModule, imports, instantiateCore = WebAssembly.instantiate) ${body}`, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  if ((closed as unknown as { parseDiagnostics: unknown[] }).parseDiagnostics.length) throw new Error("browser component factory: invalid closed source");
  const requested = new Set<string>();
  const requiredInterfaces = new Set<string>();
  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node) || ts.isImportEqualsDeclaration(node) || ts.isExportDeclaration(node)) throw new Error("browser component factory: executable import");
    if (ts.isMetaProperty(node) && node.keywordToken === ts.SyntaxKind.ImportKeyword) throw new Error("browser component factory: residual module identity");
    if (ts.isIdentifier(node) && node.text === "imports" && !ts.isParameter(node.parent)) {
      if (!ts.isElementAccessExpression(node.parent) || node.parent.expression !== node || !ts.isStringLiteral(node.parent.argumentExpression)) throw new Error("browser component factory: dynamic interface access");
      requiredInterfaces.add(node.parent.argumentExpression.text);
    }
    if (ts.isIdentifier(node) && ["fetch", "eval", "importScripts"].includes(node.text)) throw new Error("browser component factory: external loader reference");
    if (ts.isElementAccessExpression(node) && ts.isStringLiteral(node.argumentExpression) && ["fetch", "eval", "importScripts"].includes(node.argumentExpression.text)) throw new Error("browser component factory: external loader reference");
    if (ts.isCallExpression(node)) {
      if (node.expression.kind === ts.SyntaxKind.ImportKeyword || (ts.isIdentifier(node.expression) && ["fetch", "eval", "Function"].includes(node.expression.text)) || (ts.isPropertyAccessExpression(node.expression) && ["fetch", "eval"].includes(node.expression.name.text))) throw new Error("browser component factory: dynamic code or network loader");
      if (ts.isIdentifier(node.expression) && node.expression.text === "getCoreModule") {
        const argument = node.arguments[0];
        if (node.arguments.length !== 1 || !argument || !ts.isStringLiteral(argument)) throw new Error("browser component factory: dynamic core selector");
        requested.add(argument.text);
      }
    }
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && ["URL", "Function", "Worker", "SharedWorker", "WebSocket", "XMLHttpRequest"].includes(node.expression.text)) throw new Error("browser component factory: external executable resource");
    ts.forEachChild(node, visit);
  };
  visit(closed);
  const admittedInterfaces = new Set(control.importInterfaces ?? []);
  if (admittedInterfaces.size > 64 || admittedInterfaces.size !== (control.importInterfaces?.length ?? 0) || admittedInterfaces.size !== requiredInterfaces.size || [...admittedInterfaces].some(name => !/^[a-z0-9][a-z0-9-]*:[a-z0-9][a-z0-9-]*\/[a-z0-9][a-z0-9-]*@[0-9]+\.[0-9]+\.[0-9]+$/.test(name) || !requiredInterfaces.has(name))) throw new Error("browser component factory: import interface manifest mismatch");
  const names = new Set<string>();
  let total = 0;
  for (const core of cores) {
    if (!/^[a-zA-Z0-9_-]+\.core\d*\.wasm$/.test(core.name) || names.has(core.name) || !requested.has(core.name) || core.bytes.byteLength < 8) throw new Error("browser component factory: invalid or duplicate core");
    names.add(core.name);
    total += core.bytes.byteLength;
    if (total > 128 * 1024 * 1024) throw new Error("browser component factory: core byte bound");
  }
  if (names.size !== requested.size) throw new Error("browser component factory: missing core");
  const table: Record<string, { length: number; compressedLength: number; chunks: string[] }> = Object.create(null);
  let completed = 0;
  for (const core of cores) {
    check();
    const compressed = deflateRawSync(core.bytes, { level: 9 });
    const chunks: string[] = [];
    for (let offset = 0; offset < compressed.byteLength; offset += 48 * 1024) {
      check();
      chunks.push(compressed.subarray(offset, Math.min(offset + 48 * 1024, compressed.byteLength)).toString("base64"));
      await new Promise<void>(resolve => setTimeout(resolve, 0));
    }
    completed += core.bytes.byteLength;
    control.progress?.(completed, total);
    table[core.name] = { length: core.bytes.byteLength, compressedLength: compressed.byteLength, chunks };
  }
  check();
  return `${modifier}function __semioInstantiate(getCoreModule, imports, instantiateCore = WebAssembly.instantiate) ${body}
const __semioRequiredInterfaces = Object.freeze(${JSON.stringify([...requiredInterfaces].sort())});
const __semioEmbeddedCores = Object.freeze(Object.fromEntries(Object.entries(${JSON.stringify(table)}).map(([name, value]) => [name, Object.freeze({ length: value.length, compressedLength: value.compressedLength, chunks: Object.freeze(value.chunks) })])));
async function instantiateFreshComponent(imports, control = {}) {
  const check = () => { if (control.signal?.aborted) throw new Error("browser component factory: cancelled"); };
  check();
  if (!imports || typeof imports !== "object" || Reflect.ownKeys(imports).length !== __semioRequiredInterfaces.length) throw new Error("browser component factory: runtime import manifest mismatch");
  for (const name of __semioRequiredInterfaces) {
    const descriptor = Object.getOwnPropertyDescriptor(imports, name);
    if (!descriptor || !("value" in descriptor) || !descriptor.value || typeof descriptor.value !== "object" || Array.isArray(descriptor.value)) throw new Error("browser component factory: runtime import manifest mismatch");
  }
  const pending = [];
  const compileCore = async (name) => {
    check();
    if (!Object.hasOwn(__semioEmbeddedCores, name)) throw new Error("browser component factory: unknown core");
    const core = __semioEmbeddedCores[name];
    const compressed = new Uint8Array(core.compressedLength);
    const bytes = new Uint8Array(core.length);
    try {
      let offset = 0;
      for (const chunk of core.chunks) {
        check();
        const decoded = atob(chunk);
        if (offset + decoded.length > compressed.length) throw new Error("browser component factory: core length mismatch");
        for (let index = 0; index < decoded.length; index++) compressed[offset++] = decoded.charCodeAt(index);
        await new Promise(resolve => setTimeout(resolve, 0));
      }
      if (offset !== compressed.length) throw new Error("browser component factory: core length mismatch");
      const reader = new Blob([compressed]).stream().pipeThrough(new DecompressionStream("deflate-raw")).getReader();
      let inflated = 0;
      for (;;) {
        check();
        const { value, done } = await reader.read();
        if (done) break;
        if (inflated + value.length > bytes.length) { await reader.cancel(); throw new Error("browser component factory: core length mismatch"); }
        bytes.set(value, inflated);
        inflated += value.length;
        control.onProgress?.({ phase: "decode", core: name, completed: inflated, total: core.length });
      }
      check();
      if (inflated !== core.length) throw new Error("browser component factory: core length mismatch");
      control.onProgress?.({ phase: "compile", core: name, completed: 0, total: core.length });
      const module = await WebAssembly.compile(bytes);
      check();
      return module;
    } finally { compressed.fill(0); bytes.fill(0); }
  };
  const getCoreModule = (name) => {
    const operation = compileCore(name);
    operation.catch(() => {});
    pending.push(operation);
    return operation;
  };
  control.onProgress?.({ phase: "instantiate", completed: 0, total: ${cores.length} });
  try {
    const instance = await __semioInstantiate(getCoreModule, imports);
    check();
    return instance;
  } finally { await Promise.allSettled(pending); }
}
`;
}

/** 🔤️ The exact bag handed to `createBrowserBundleTests` — `typeof` of the live bindings, so it cannot drift. */
export type BrowserBundleTestDependencies = Readonly<{
  readonly browserActorAsyncImports: typeof browserActorAsyncImports;
  readonly browserActorImportAdmissionV1: typeof browserActorImportAdmissionV1;
  readonly browserActorInterfaces: typeof browserActorInterfaces;
  readonly browserBundleValidator: typeof browserBundleValidator;
  readonly buildBrowserCodegenModule: typeof buildBrowserCodegenModule;
  readonly buildClosedBrowserActorArtifactOwned: typeof buildClosedBrowserActorArtifactOwned;
  readonly buildClosedBrowserActorArtifactV1: typeof buildClosedBrowserActorArtifactV1;
  readonly captureBrowserActorRuntime: typeof captureBrowserActorRuntime;
  readonly captureBrowserCodegenSources: typeof captureBrowserCodegenSources;
  readonly closeBrowserCodegenModule: typeof closeBrowserCodegenModule;
  readonly closedBrowserActorBundle: typeof closedBrowserActorBundle;
  readonly closedBrowserActorBundleFromRuntime: typeof closedBrowserActorBundleFromRuntime;
  readonly closedBrowserComponentFactory: typeof closedBrowserComponentFactory;
  readonly validateAsyncTaskReturnLift: typeof validateAsyncTaskReturnLift;
  readonly dirname: typeof dirname;
  readonly exactExecutableFingerprint: typeof exactExecutableFingerprint;
  readonly join: typeof join;
  readonly lstatSync: typeof lstatSync;
  readonly mkdirSync: typeof mkdirSync;
  readonly mkdtempSync: typeof mkdtempSync;
  readonly parseBrowserActorCodegenManifest: typeof parseBrowserActorCodegenManifest;
  readonly readdirSync: typeof readdirSync;
  readonly readFileSync: typeof readFileSync;
  readonly realpathSync: typeof realpathSync;
  readonly renameSync: typeof renameSync;
  readonly sealBrowserCodegenPolicy: typeof sealBrowserCodegenPolicy;
  readonly ts: typeof ts;
  readonly writeFileSync: typeof writeFileSync;
}>;
if (isMainModuleV1(import.meta.url)) {
  if (process.argv[2] === "test" && process.argv[3] === "descriptor-contract") {
    const result = startToolV1(runtimeCommandNameV1(), ["test", join(browserBundleDirectory, "🛂️descriptor/🧪️tests/🟦️.ts")], { stdio: ["ignore", "inherit", "inherit"] });
    process.exit(await toolExitV1(result));
  }
  const command = process.argv[2] ?? "runtime-check";
  assert(["runtime-check", "pending-host-close-check"].includes(command), `actor import test: unknown command ${command}`);
  const { testCanonicalActorAsyncImport } = await import("./🧪️tests/🌊️actor-import/🟦️.ts");
  const run = (invocation: ScriptInvocation) => testCanonicalActorAsyncImport(browserActorRepoRoot, invocation, join(browserBundleDirectory, "dist", command), undefined, { close: (source, cores, control) => closedBrowserActorBundle(source, cores, invocation, scriptCompilerAdmissionControlV1(invocation,"browser:canonical",0),control), build: buildClosedBrowserActorArtifactV1 }, true);
  if (process.env[SCRIPT_PROCESS_INVOCATION_ENV] !== undefined) await receiveScriptProcessInvocation(process.env, run);
  else await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "browser-bundle", maximumElapsedMilliseconds: 0 }, {}, Date.now()), run);
}

/** 🧵️ Runs one captured actor build, verifier or Bun worker under the exact loader proof. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:import("../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🟦️.ts").CapturedBuildCommandProofV1):Promise<void>{
 const roles=await import("../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🔏️captured-worker/🟦️.ts"),command=await import("../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🟦️.ts");
 command.requireCapturedBuildCommandV1(proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity);
 if(proof.root!==browserActorRepoRoot)throw Error("Exact captured actor source root required");
 if(args.length===1&&args[0]===roles.retainedActorWorkerRoleV1){const {runScriptProgram}=await import("../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️bun/🟦️.ts");await runScriptProgram(proof);return;}
 if(args.length!==2||![roles.retainedActorBuildRoleV1,roles.retainedActorVerifyRoleV1].includes(args[0]!)||!/^[a-f0-9]{64}$/.test(args[1]!))throw Error("Exact captured actor request required");
 await receiveScriptProcessInvocation(process.env,async invocation=>{
  const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,{requireCheckoutSnapshotRootV1}=await import("../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");await requireCheckoutSnapshotRootV1(proof.root,workspace);proof.recheck();
  const control=scriptCompilerAdmissionControlV1(invocation,"browser:retained-actor",0),chunks:Buffer[]=[];let size=0;
  for await(const chunk of process.stdin){control.signal.throwIfAborted();size+=chunk.byteLength;if(size>browserActorMaximumBytes)throw Error("Bounded actor request required");chunks.push(Buffer.from(chunk));}
  const input=Buffer.concat(chunks);if(createHash("sha256").update(input).digest("hex")!==args[1])throw Error("Exact actor request required");
  command.adoptCapturedBuildCommandV1(proof);retainedActorCapturedWorkerV1=true;
  let output:Uint8Array|undefined,compiler:Uint8Array|undefined;
  try{
   let metadata:Buffer;
   if(args[0]===roles.retainedActorBuildRoleV1){
    const result=await buildClosedBrowserActorArtifactV1(input,invocation,control);output=result.bytes;compiler=result.producer.compiler.bytes;metadata=Buffer.from(JSON.stringify({...result,bytes:undefined,producer:{...result.producer,compiler:{...result.producer.compiler,bytes:Buffer.from(compiler).toString("base64")}}}));
   }else{
    const observation=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(input)) as BrowserActorProducerInputsV1,result=await verifyBrowserActorProducerInputsV1(observation,invocation,control);
    output=Buffer.from(JSON.stringify(result));metadata=Buffer.from(JSON.stringify({schema:"semio.hub.retained-actor-verification/v1"}));
   }
   const {bunBundleStreamFramesV1}=await import("../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️bun/📤️stream/🟦️.ts"),{writeOwnedCommandOutputV1}=await import("@semio-tech/process/execution");
   proof.recheck();await requireCheckoutSnapshotRootV1(proof.root,workspace);for(const frame of bunBundleStreamFramesV1(args[1]!,[{name:"source.js",bytes:output},{name:"metadata.json",bytes:metadata}]))await writeOwnedCommandOutputV1(process.stdout,frame,control);proof.recheck();await requireCheckoutSnapshotRootV1(proof.root,workspace);
  }finally{retainedActorCapturedWorkerV1=false;input.fill(0);output?.fill(0);compiler?.fill(0);}
 });
}
