import {lstat, readFile, realpath} from "node:fs/promises";
import {join} from "node:path";
import {compileIgnoreV1, refusePathV1, scanSharedV1} from "../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {gitV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation, withIssuedResourceControlV1, type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {nativeSourceMaterializerV1} from "../../📥️source/🔏️closure/🧱️materialization/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "./🔣️.json" with {type:"json"};

const port = schema.definitions.Worker.const, gitIndex = schema.definitions.Indexed.const;
export type UnitSourceLanguage = keyof typeof policy.sources;

/** 🎯️ Recognizes a unit-source basename using the authored language selector. */
export function matchesUnitSourceV1(language: UnitSourceLanguage, name: string): boolean {
  const selector: Readonly<{names:readonly string[]; suffixes:readonly string[]; foldedSuffixes:readonly string[]}> = policy.sources[language];
  return selector.names.includes(name) || selector.suffixes.some(ending => name.endsWith(ending)) || selector.foldedSuffixes.some(ending => name.toLowerCase().endsWith(ending));
}

async function info(path: string) {
  try {return await lstat(path);}
  catch (error) {
    if ((error as {code?:string}).code === "ENOENT") return undefined;
    throw error;
  }
}

async function indexed(root: string, signal: AbortSignal): Promise<boolean> {
  const marker = await info(join(root, ".git"));
  if (marker?.isDirectory()) return (await info(join(root, ".git", "index")))?.isFile() === true;
  if (!marker?.isFile()) return false;
  const reply = await gitV1(["-C", root, "rev-parse", "--path-format=absolute", "--git-path", "index"], {cwd:root, signal, maxBuffer:4096});
  return reply.status === 0 && (await info(reply.stdout.trim()))?.isFile() === true;
}

async function replicaSources(root: string, language: UnitSourceLanguage, signal: AbortSignal): Promise<string[]> {
  const ignorePath = join(root, ".gitignore");
  const marker = await info(ignorePath);
  if (marker && !marker.isFile()) throw Error("A regular replica ignore file is required / Eine reguläre Replikat-Ignorierdatei ist erforderlich");
  const ignore = compileIgnoreV1(marker ? await readFile(ignorePath, {encoding:"utf8", signal}) : "");
  const files: string[] = [];
  await scanSharedV1(root, {...ignore, local:path => path === ".git" || path.startsWith(".git/")}, signal, entry => {
    if (entry.kind !== "file") return;
    const name = entry.path.slice(entry.path.lastIndexOf("/") + 1);
    if (matchesUnitSourceV1(language, name)) files.push(entry.path);
  });
  return files.sort();
}

async function nativeSources(root: string, language: UnitSourceLanguage, invocation: ScriptInvocation): Promise<string[] | undefined> {
  const executable = nativeSourceMaterializerV1(root, process.env);
  if (!executable) return undefined;
  return withIssuedResourceControlV1(invocation, "units:plan", 0, async control => {
    checkResourceLeaseControl(control);
    const input = Buffer.from(JSON.stringify({version:1, language}));
    const result = await captureOwnedCommandResultV1(executable, [port.argument], root, {
      control, env:{}, input:{version:1, base64:input.toString("base64")}, output:{maximumBytes:port.maximumBytes, maximumLines:1},
    });
    checkResourceLeaseControl(control);
    if (result.status === port.unavailable && result.signal === null) return undefined;
    if (result.status !== 0 || result.signal !== null || result.stderr !== "") throw Error("Native unit inventory failed / Das native Einheiteninventar ist fehlgeschlagen");
    const reply = JSON.parse(result.stdout);
    if (reply?.version !== 1 || Object.keys(reply).length !== 2 || !Array.isArray(reply.files) || reply.files.some((path: unknown) => typeof path !== "string" || path.split("/").some(part => part === "" || part === "." || part === ".."))) throw Error("Invalid native unit inventory / Ungültiges natives Einheiteninventar");
    return (reply.files as string[]).filter(path => refusePathV1(path) === undefined).sort();
  });
}

/** 🧾️ Confirms only the selected Git-tracked rows, preserving Git's untracked membership and ordering. */
export async function projectIndexedUnitSourcesV1(root:string,stream:string,signal:AbortSignal):Promise<string[]> {
  const candidates = new Map<string,boolean>();
  const invalid = () => Error("Invalid Git unit inventory / Ungültiges Git-Einheiteninventar");
  if (stream && !stream.endsWith("\0")) throw invalid();
  for (const row of stream.split("\0").slice(0,-1)) {
    signal.throwIfAborted();
    const tag = row[0]!, path = row.slice(2), tracked = gitIndex.tracked.includes(tag);
    if (row[1] !== " " || !path || path.split("/").some(part => !part || part === "." || part === "..")
        || (process.platform === "win32" && /[:\\]/.test(path))
        || (!tracked && tag !== gitIndex.untracked)) throw invalid();
    candidates.set(path, tracked || candidates.get(path) === true);
  }
  const present: string[] = [];
  for (const [path, tracked] of candidates) {
    signal.throwIfAborted();
    if (tracked) {
      try {await lstat(join(root,path));}
      catch (error) {
        if (["ENOENT","ENOTDIR"].includes((error as {code:string}).code)) continue;
        throw error;
      }
    }
    present.push(path);
  }
  return present;
}

/** 📁️ Selects indexed Git sources or inventories the explicit physical replica root. */
export async function unitSourcesV1(directory: string, signal: AbortSignal, patterns: readonly string[], language: UnitSourceLanguage, invocation: ScriptInvocation): Promise<readonly string[]> {
  signal.throwIfAborted();
  const root = await realpath(directory);
  if (await indexed(root, signal)) {
    await advanceScriptInvocation(invocation, "units:inventory:index", "running");
    const exclusions = language === "python" ? policy.python.skipDirectories.map(name => `:(exclude,glob)**/${name}/**`) : [];
    const result = await gitV1(["-C", root, ...gitIndex.arguments, ...patterns, ...exclusions], {cwd:root, signal, maxBuffer:256 * 1024 * 1024});
    if (result.status !== 0) throw Error(`git ls-files failed (${result.status})\ngit ls-files fehlgeschlagen (${result.status})`);
    return projectIndexedUnitSourcesV1(root,result.stdout,signal);
  }
  await advanceScriptInvocation(invocation, "units:inventory:physical", "running");
  const native = await nativeSources(root, language, invocation);
  signal.throwIfAborted();
  const files = native ?? await replicaSources(root, language, signal);
  await advanceScriptInvocation(invocation, native === undefined ? "units:inventory:replica" : "units:inventory:native", "running");
  return files;
}
