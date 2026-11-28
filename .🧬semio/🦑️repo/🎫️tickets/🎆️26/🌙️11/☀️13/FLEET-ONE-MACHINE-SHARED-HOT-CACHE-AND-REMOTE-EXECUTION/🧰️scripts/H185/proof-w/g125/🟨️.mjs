import{isOpaqueSourcePathV1,opaqueSourceInputExclusionsV1}from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/👻️opaque-source/🟨️.mjs";
import { buildSchedulingDomainOfV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🗓️scheduling/🟦️.ts";
import{REVISION_POLICY_V1,physicalSourceOriginV1}from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import limitsSchema from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧬️schema/🔣️.json"with{type:"json"};
import managersV1 from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs";
const javascriptManagerV1 = managersV1.selectedManagerV1("javascript");
import{captureSourceInputInventoryV1,captureCargoLockInventoryV1}from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/📋️data/📥️load/🟨️.mjs";
import {repositoryBuildGraphWriterDirectoryV1, withBuildGraphOptionalPublicationV1, withBuildGraphOptionalPublicationsV1, noteBuildGraphStagedLeafV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs";
import { brotliDecompressSync } from "node:zlib";
import { createRequire } from "node:module";
import { createCargoResolutionContextV1, cargoResolutionPartsV1, flushCargoReceiptsV1, readCargoResolutionPolicyV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🦀️resolution/🟦️.ts";
import { createCargoReceiptWriterV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🦀️resolution/💾️receipt/🟨️.mjs";
import resolutionDocument from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🦀️resolution/🔣️.json" with { type: "json" };
import { createHash, randomBytes, randomUUID } from "node:crypto";
import { sha256DelimitedHexV1, sha256FirstByteV1, sha256HexV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧂️text-bytes/🟨️.mjs";
import { mkdirSync, readFileSync, lstatSync, rmSync, existsSync as persistedExists } from "node:fs";
import { concurrentEditV1, retryOnConcurrentEditSyncV1, publishFileDurablySyncV1 } from "../../../../../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { fileURLToPath } from "node:url";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { adoptVerifiedBlockV1, observedFs } from "../g122/🟨️.mjs";
import { ownerOfProjectV1, ownerTreeGlobsV1, ownerViewV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🌳️owner-view/🟨️.mjs";
import { toolchainsActivatedByV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🪛️toolchain-activation/🟨️.mjs";
import { GRAPH_MEMORY_POLICY_V1 } from "../g133/🟨️.mjs";
import { interfaceClosureFilesV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️interface/🟦️.ts";

const { existsSync, readdirSync } = observedFs;

/** 🔤️ The characters of a portable input pattern that a regular expression must escape or that make it a glob, compiled once instead of once per character. */
const REGEX_METACHARACTER_V1 = /[\^$.*+?()[\]{}|]/g, GLOB_CHARACTER_V1 = /[!*?{}[\]]/u;

function compileBuildInputPatternV1(pattern) {
  const compile=(source)=>{
    let result="";
    for(let index=0;index<source.length;index++){
      const character=source[index];
      if(["!","?","+","*","@"].includes(character)&&source[index+1]==="("){
        let depth=1,end=index+2;for(;end<source.length&&depth;end++){if(source[end]==="(")depth++;else if(source[end]===")")depth--;}
        if(depth)throw Error("Unclosed source input glob");
        const contents=source.slice(index+2,end-1),alternatives=[];let nested=0,start=0;
        for(let cursor=0;cursor<=contents.length;cursor++){if(contents[cursor]==="(")nested++;else if(contents[cursor]===")")nested--;if(cursor===contents.length||contents[cursor]==="|"&&!nested){alternatives.push(compile(contents.slice(start,cursor)));start=cursor+1;}}
        const group="(?:"+alternatives.join("|")+")";
        if(character==="!"){const suffix=source.slice(end).split("/")[0];result+="(?!"+group+compile(suffix)+"(?:/|$))[^/]*";}
        else result+=group+(character==="@"?"":character);
        index=end-1;continue;
      }
      if(character==="{"){
        let depth=1,end=index+1;const parts=[];let from=index+1;for(;end<source.length&&depth;end++){const mark=source[end];if(mark==="{")depth++;else if(mark==="}"){depth--;if(!depth)break;}else if(mark===","&&depth===1){parts.push(source.slice(from,end));from=end+1;}}if(depth)throw Error("Unclosed source input alternatives");parts.push(source.slice(from,end));result+="(?:"+parts.map(compile).join("|")+")";index=end;continue;
      }
      if(character==="["){
        const end=source.indexOf("]",index+1);if(end<0)throw Error("Unclosed source input class");result+="["+(source[index+1]==="!"?"^"+source.slice(index+2,end):source.slice(index+1,end))+"]";index=end;continue;
      }
      if(character==="*"&&source[index+1]==="*"){index++;if(source[index+1]==="/"){result+="(?:.*/)?";index++;}else result+=".*";}
      else if(character==="*")result+="[^/]*";
      else if(character==="?")result+="[^/]";
      else result+=character.replace(REGEX_METACHARACTER_V1,"\\$&");
    }
    return result;
  };
  return new RegExp("^"+compile(pattern)+"$","u");
}

/** 🧵️ Matches portable source globs consistently across Node and Bun without build-tool imports. */
export function buildInputPathMatchesV1(path,pattern) { return compileBuildInputPatternV1(pattern).test(path); }

/** 🎯️ Compiles one portable predicate for an operation-owned input pattern. */
export function createBuildInputPathMatcherV1(pattern){const expression=compileBuildInputPatternV1(pattern);return path=>expression.test(path);}

/** 🧮️ Interns equivalent project/workspace coordinates before backends compile native glob sets. */
export function deduplicateProjectInputs(inputs, root) {
  const keys = new Set(), projectRoot = root === "." ? "{workspaceRoot}" : `{workspaceRoot}/${root}`;
  return inputs.filter(input => {
    const key = typeof input === "string" ? input.replaceAll("{projectRoot}", projectRoot) : JSON.stringify(input);
    if (keys.has(key)) return false;
    keys.add(key);
    return true;
  });
}

/** 🧾️ Publishes identical content-addressed closure bytes atomically across independent graph writers. */
const VERIFIED_CLOSURES_V1=new Map();

/** 📤️ Publishes identical closure bytes crash-safely (synced temporary file, rename, synced directory); a replaced directory entry uses the bounded read retry, while stable identity violations fail. An unchanged verified stamp avoids reading bytes again. A stable leaf whose bytes differ from the content addressed bytes is a torn or corrupt cache entry and is retired by atomically replacing it with the correct bytes under this writer's custody. */
function publishInputClosureV1(path,contract){
 const verify=()=>retryOnConcurrentEditSyncV1("read",()=>{const row=lstatSync(path);if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1){const current=lstatSync(path);if(current.dev!==row.dev||current.ino!==row.ino)throw concurrentEditV1("identity",path);throw Error("Original immutable input closure bytes required");}if(row.size!==Buffer.byteLength(contract)){const current=lstatSync(path);if(current.dev!==row.dev||current.ino!==row.ino)throw concurrentEditV1("identity",path);return false;}const known=VERIFIED_CLOSURES_V1.get(path);if(known&&known.ino===row.ino&&known.size===row.size&&known.mtimeMs===row.mtimeMs&&known.ctimeMs===row.ctimeMs)return true;if(!readFileSync(path).equals(Buffer.from(contract)))return false;if(VERIFIED_CLOSURES_V1.size>=VERIFIED_CLOSURES_LIMIT_V1)VERIFIED_CLOSURES_V1.clear();VERIFIED_CLOSURES_V1.set(path,{ino:row.ino,size:row.size,mtimeMs:row.mtimeMs,ctimeMs:row.ctimeMs});return true;});
 if(persistedExists(path)&&verify())return;
 const temporary=join(dirname(path),"~"+randomUUID());if([path,temporary].some(value=>value.length>REVISION_POLICY_V1.maximumPathUnits||[...value].length>REVISION_POLICY_V1.maximumPathUnits))throw Error("Input closure staging path exceeds "+REVISION_POLICY_V1.maximumPathUnits+" characters");try{VERIFIED_CLOSURES_V1.delete(path);publishFileDurablySyncV1(temporary,path,Buffer.from(contract));if(!verify())throw Error("Original immutable input closure bytes required");noteBuildGraphStagedLeafV1(path);}finally{rmSync(temporary,{force:true});}
}

/** 🛰️ Adopts the leaves a farm worker staged into the graph under this process's writer custody, in the order that keeps every reference satisfied: content-addressed closures and blocks first (the first writer wins and every later copy is verified against it), the record that names them last. A receipt or pack that stands is the first writer's and keeps standing (receipts are sealed and checked when they are used); the optional leaves of one call are one batched publication. A block the adoption verified is registered as verified, so its first reader does not validate it again. Answers how many leaves were published, how many already stood and the reason for a publication refusal. */
export function adoptStagedGraphLeavesV1(workspaceRoot, stagingRoot, names) {
  const root = resolve(stagingRoot), closures = [], optional = [], plan = { published: 0, present: 0, declined: false };
  for (const name of names) {
    const [namespace, ...rest] = name.split("/"), leaf = rest.join("/"), source = join(root, namespace, ...rest);
    if (!leaf || rest.some(part => part === "" || part === ".." || part === ".") || !["inference", "build-input-closures", "build-lock-closures"].includes(namespace)) throw Error("Relative staged graph leaf of a declared namespace required: " + name);
    if (namespace !== "inference") {
      const bytes = readFileSync(source);
      if (!/^[a-f0-9]{64}\.json$/u.test(leaf) || createHash("sha256").update(bytes).digest("hex") !== leaf.slice(0, -5)) throw Error("Closure content differs from its name: " + name);
      closures.push([namespace, leaf, bytes]);
      continue;
    }
    const target = join(repositoryBuildGraphWriterDirectoryV1(workspaceRoot, "inference"), ...rest), block = /(?:^|\/)ob\/([a-f0-9]{64})\.br$/u.exec(leaf), record = /(?:^|\/)np\/[a-f0-9]{24}\.json$/u.test(leaf);
    let standing;
    try { standing = lstatSync(target); } catch (error) { if (error?.code !== "ENOENT") throw error; }
    if (standing !== undefined && !block && !record) { plan.present++; continue; }
    const bytes = readFileSync(source);
    let text;
    if (block) {
      const inflated = brotliDecompressSync(bytes);
      if (createHash("sha256").update(inflated).digest("hex") !== block[1]) throw Error("Block content differs from its name: " + name);
      text = inflated.toString("utf8");
    }
    if (standing !== undefined && standing.size === bytes.byteLength && readFileSync(target).equals(bytes)) { plan.present++; if (text !== undefined) adoptVerifiedBlockV1(target, text); continue; }
    optional.push({ target, bytes, text, previous: standing?.size ?? 0, last: record });
  }
  for (const [namespace, leaf, bytes] of closures) publishInputClosureV1(join(repositoryBuildGraphWriterDirectoryV1(workspaceRoot, namespace), leaf), bytes);
  if (!optional.length) return plan;
  optional.sort((a, b) => Number(a.last) - Number(b.last));
  const peakBytes = optional.reduce((sum, row) => sum + row.bytes.byteLength, 0), retainedDeltaBytes = optional.reduce((sum, row) => sum + Math.min(row.bytes.byteLength, row.bytes.byteLength - row.previous), 0);
  plan.declined = !withBuildGraphOptionalPublicationsV1(optional.map(row => row.target), { peakBytes, retainedDeltaBytes }, () => {
    for (const { target, bytes } of optional) {
      const temporary = /\.(?:pack|idx)$/u.test(target) ? `${target}.${randomBytes(4).toString("hex")}.tmp` : `${target}.${process.pid}.${Date.now()}.tmp`;
      mkdirSync(dirname(target), { recursive: true });
      publishFileDurablySyncV1(temporary, target, bytes);
    }
  }, reason => { plan.reason = reason; });
  if (!plan.declined) { plan.published = optional.length; for (const row of optional) if (row.text !== undefined) adoptVerifiedBlockV1(row.target, row.text); }
  return plan;
}

/** 📍️ Projects the project-root sentinel into a repository-relative Cargo manifest. */
export function cargoManifestInputV1(root){return root==="."?"Cargo.toml":`${root}/Cargo.toml`;}

/** 🔒️ A lock projection is batched by the same native hasher without compiler subprocesses. */
export function cargoLockInput(manifest, workspaceRoot) {
  const captured = captureCargoLockInventoryV1({ version: 1, manifest },workspaceRoot), contract = captured.text, key = sha256HexV1(contract), directory = repositoryBuildGraphWriterDirectoryV1(workspaceRoot,"build-lock-closures"), path = join(directory, `${key}.json`);
  publishInputClosureV1(path,contract);
  return { env: `SEMIO_CARGO_LOCK_${key}` };
}

const INVENTORY_MEMO_V1 = new Map(), INVENTORY_MEMO_LIMIT_V1 = limitsSchema.definitions.Limits.const.inventoryMemoLimit, CHUNK_CUTS_V1 = new Map(), CHUNK_CUTS_LIMIT_V1 = limitsSchema.definitions.Limits.const.chunkCutsLimit, VERIFIED_CLOSURES_LIMIT_V1 = limitsSchema.definitions.Limits.const.verifiedClosureLimit;
/** 🕊️ Forgets the in-process memo of captured inventories and verified closure stamps (they only save recomputation). */
export function releaseInputMemoryV1() { INVENTORY_MEMO_V1.clear(); VERIFIED_CLOSURES_V1.clear(); CHUNK_CUTS_V1.clear(); }
/** 🧮️ The memos of this module as rows of the report of retained memory. */
export function inputCollectionsV1() { return [{ name: "inputs:inventoryMemo", entries: INVENTORY_MEMO_V1.size, sample: () => [...INVENTORY_MEMO_V1.values()].slice(0, 16) }, { name: "inputs:verifiedClosures", entries: VERIFIED_CLOSURES_V1.size, bytes: VERIFIED_CLOSURES_V1.size * 200 }, { name: "inputs:chunkCuts", entries: CHUNK_CUTS_V1.size, sample: () => [...CHUNK_CUTS_V1.values()].slice(0, 16) }]; }

/** 🏷️ Names a library helper file relative to the inferred workspace, or nothing when the library does not live inside it: an isolated dataset workspace holds only authored Source, so the helper is implementation authority there, never a workspace input. */
function inWorkspaceV1(workspaceRoot, path) {
  const local = relative(workspaceRoot, path).split("\\").join("/");
  return local === ".." || local.startsWith("../") || isAbsolute(local) ? undefined : local;
}
/** 🗃️ Reuses the immutable captured inventory of an identical file roster: it is a pure function of the roster and the workspace root, and thousands of projects share the same command closure. */
function capturedInventoryV1(files, workspaceRoot) {
  const key = sha256DelimitedHexV1(files, "\0", workspaceRoot), known = INVENTORY_MEMO_V1.get(key);
  if (known !== undefined) return known;
  const captured = captureSourceInputInventoryV1({ version: 1, files }, workspaceRoot);
  if (INVENTORY_MEMO_V1.size >= INVENTORY_MEMO_LIMIT_V1) INVENTORY_MEMO_V1.delete(INVENTORY_MEMO_V1.keys().next().value);
  INVENTORY_MEMO_V1.set(key, captured);
  return captured;
}

const resolutionPolicy = readCargoResolutionPolicyV1(resolutionDocument), resolutionRuns = new WeakMap();
let tomlParser;

/** 🦀️ Refreshes the resolution receipts of one crate while the graph is built, under the graph writer's custody: every manifest of one graph construction is read and digested once through plain reads (the receipts are validated by digest when they are used, so these reads need no observation), a receipt whose digests still hold costs no derivation, and a failing crate simply has no receipt. */
async function warmCargoResolutionV1(workspaceRoot, scripts, manifest, context) {
  try {
    const key = typeof scripts === "object" && scripts !== null ? scripts : context;
    let run = resolutionRuns.get(key);
    if (!run) {
      tomlParser ??= createRequire(import.meta.url)("@iarna/toml").parse;
      const bytes = (path) => { try { return readFileSync(join(workspaceRoot, path)); } catch (error) { if (error?.code === "ENOENT" || error?.code === "ENOTDIR") return null; throw error; } };
      const digest = (buffer) => createHash("sha256").update(buffer).digest("hex");
      const host = { read: async (path) => { const buffer = bytes(path); return buffer === null ? null : { value: tomlParser(buffer.toString("utf8")), sha: digest(buffer) }; }, digest: async (path) => { const buffer = bytes(path); return buffer === null ? null : digest(buffer); } };
      resolutionRuns.set(key, run = createCargoResolutionContextV1(host, resolutionPolicy, createCargoReceiptWriterV1(repositoryBuildGraphWriterDirectoryV1(workspaceRoot, "inference"), withBuildGraphOptionalPublicationV1, typeof scripts?.context?.cargoReceiptArchive === "string" ? scripts.context.cargoReceiptArchive : undefined), GRAPH_MEMORY_POLICY_V1.maximumParsedManifests));
    }
    await cargoResolutionPartsV1(run, manifest, { tolerant: true });
    await flushCargoReceiptsV1(run);
  } catch {}
}

/** ✂️ Cuts a sorted roster into content-defined chunks: a chunk ends after the first path whose digest byte is a multiple of 128 once it holds 16 paths, so one added or removed path changes one or two chunks and every other chunk stays the identical content-addressed file. Rosters of thousands of targets differ in a few paths of a shared base; whole-roster files made every such difference a new 180 KB file (4 GB, +16 MiB per minute of graph building), chunks make it one new 12 KB file. */
export function splitInputClosureV1(files) {
  const chunks = []; let current = [];
  for (const file of files) {
    current.push(file);
    if (current.length >= INPUT_CLOSURE_CHUNK_MINIMUM_V1 && chunkEndsAfterV1(file)) { chunks.push(current); current = []; }
  }
  if (current.length) chunks.push(current);
  return chunks;
}
const INPUT_CLOSURE_CHUNK_MINIMUM_V1 = limitsSchema.definitions.Limits.const.closureChunkMinimum, INPUT_CLOSURE_CHUNK_MODULUS_V1 = limitsSchema.definitions.Limits.const.closureChunkModulus;

/** ❓️ Whether a chunk ends after this path: a pure function of the path, asked again for every roster that holds it, so it is answered once per path until the memo is released. */
function chunkEndsAfterV1(file) {
  let ends = CHUNK_CUTS_V1.get(file);
  if (ends === undefined) {
    if (CHUNK_CUTS_V1.size >= CHUNK_CUTS_LIMIT_V1) CHUNK_CUTS_V1.clear();
    ends = sha256FirstByteV1(file) % INPUT_CLOSURE_CHUNK_MODULUS_V1 === 0;
    CHUNK_CUTS_V1.set(file, ends);
  }
  return ends;
}

/** 🧱️ The files whose bytes a compacted group names besides its exact files, because the value of a closure token is computed by their code: the inventory admission and reader, the digest and the lock reader with their schemas. The module that composes the groups is not among them (its output is the inventory, which names the token), and a file a scheduling domain declares output-neutral is filtered by `compactionHelperPathsV1`, so the group obeys the same table as every command closure. */
const COMPACTION_HELPERS_V1 = Object.freeze(["./🔏️revision/🟨️.mjs", "./🔏️revision/🧬️schema/🔣️.json", "./📋️data/🟨️.mjs", "./📋️data/📥️load/🟨️.mjs", "./📋️data/🧬️schema/🔣️.json", "./🧮️digest/📥️read/🟨️.mjs", "./🧮️digest/📥️read/🧬️schema/🔣️.json", "./🔒️lock/🔣️schema.json", "./💾️storage/🟨️.mjs", "./💾️storage/📒️ledger/🟨️.mjs", "./💾️storage/🧬️schema/🔣️.json", "../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json", "./🧮️digest/🟨️.mjs", "./🧮️digest/🔣️schema.json", "./🔒️lock/📥️read/🟨️.mjs", "./🔒️lock/🟨️.mjs"]);

/** 🪢️ The workspace relative helper files of a compacted group: the helper list without the files the scheduling table gives to a domain (custody of stores and ledgers decides where bytes live, never what a closure digests to). */
export function compactionHelperPathsV1(workspaceRoot, origin = physicalSourceOriginV1(import.meta.url, import.meta.semioPhysicalSourceURL)) {
  return COMPACTION_HELPERS_V1.map(path => inWorkspaceV1(workspaceRoot, fileURLToPath(new URL(path, origin)))).filter(path => path !== undefined && buildSchedulingDomainOfV1(path) === undefined);
}

/** 🤝️ Shares exact inventories while backends hash their current byte digest once per unique closure. */
export function compactSourceInputs(inputs, workspaceRoot, root = ".", digest = "bytes") {
  const candidates = [...new Set(inputs.filter(input => typeof input === "string" && input.startsWith("{workspaceRoot}/") && !GLOB_CHARACTER_V1.test(input.slice("{workspaceRoot}/".length))))].sort();
  const selected = new Set(candidates), remaining = inputs.filter(input => !selected.has(input));
  const residual = remaining.some(input => typeof input === "string" && !input.startsWith("!")) ? remaining : remaining.filter(input => typeof input !== "string" || !input.startsWith("!"));
  let exact = candidates;
  if (exact.length < 1) return inputs;
  const projectRoot = root === "." ? "." : root, normalize = input => input.replaceAll("{projectRoot}", projectRoot).replaceAll("{workspaceRoot}/", ""), exclusions = inputs.filter(input => typeof input === "string" && input.startsWith("!") && !input.startsWith("!^"));
  if (exclusions.length) {
    const paths = exact.map(normalize), excluded = paths.map(() => false), patterns = new Map();
    for (const input of exclusions) {
      const pattern=normalize(input.slice(1));
      for (const [index,path] of paths.entries()) {
        if(excluded[index])continue;
        let matcher=patterns.get(pattern);
        if(!matcher){matcher=compileBuildInputPatternV1(pattern);patterns.set(pattern,matcher);}
        excluded[index]=matcher.test(path);
      }
    }
    exact = exact.filter((input, index) => !excluded[index]);
  }
  if (exact.length < 1) return residual;
  const helpers = compactionHelperPathsV1(workspaceRoot);
  const listed = [...new Set([...exact.map(input => input.slice("{workspaceRoot}/".length)), ...helpers])].sort(), files = digest === "interface" ? [...interfaceClosureFilesV1(listed)] : listed; let directory;
  const tokens = (digest === "interface" ? [files] : splitInputClosureV1(files)).map(chunk => { const contract = capturedInventoryV1(chunk, workspaceRoot).text, key = sha256HexV1(contract); directory ??= repositoryBuildGraphWriterDirectoryV1(workspaceRoot,"build-input-closures"); publishInputClosureV1(join(directory, `${key}.json`), contract); return { env: `SEMIO_SOURCE_CLOSURE_${key}` }; });
  const script = fileURLToPath(new URL("./🧮️digest/🟨️.mjs", physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL))), schema = fileURLToPath(new URL("./🧮️digest/🔣️schema.json", physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL)));
  return [...residual, ...[script, schema].map(path => inWorkspaceV1(workspaceRoot, path)).filter(path => path !== undefined).map(path => `{workspaceRoot}/${path}`), ...tokens];
}

/** 🧬️ Keeps output negations only where a positive source scope can observe those outputs. */
export function sourceOutputOverlaps(output, inputs, root) {
  return inputs.some(input => {
    if (typeof input !== "string" || input.startsWith("!") || !/^\{(?:projectRoot|workspaceRoot)\}\//u.test(input)) return false;
    const source = input.replaceAll("{projectRoot}/", root === "." ? "" : `${root}/`).replaceAll("{workspaceRoot}/", ""), wildcard = source.search(GLOB_CHARACTER_V1), prefix = wildcard < 0 ? source : source.slice(0, wildcard).replace(/[^/]*$/u, "").replace(/\/$/u, "");
    return !prefix || output === prefix || output.startsWith(prefix + "/") || prefix.startsWith(output + "/");
  });
}

/** 🗂️ Shares repeated arrays inside one project while retaining native batching and exact membership. */
export function internProjectInputGroups(groups) {
  const names = Object.keys(groups), entries = new Map();
  for (const name of names) for (const input of groups[name]) {
    const key = JSON.stringify(input), entry = entries.get(key) ?? { input, names: [] };
    if (!entry.names.includes(name)) entry.names.push(name);
    entries.set(key, entry);
  }
  const shared = new Map();
  for (const [key, entry] of entries) if (entry.names.length > 1) {
    const membership = JSON.stringify(entry.names), group = shared.get(membership) ?? { names: entry.names, keys: new Set(), inputs: [] };
    group.keys.add(key); group.inputs.push(entry.input); shared.set(membership, group);
  }
  const result = { ...groups };
  for (const group of shared.values()) {
    if (group.inputs.length < 4) continue;
    const name = `sharedSources${createHash("sha256").update(JSON.stringify(group.inputs)).digest("hex").slice(0, 16)}`;
    if (Object.hasOwn(result, name)) throw Error("Shared source group identity collision");
    result[name] = group.inputs;
    for (const owner of group.names) result[owner] = [...result[owner].filter(input => !group.keys.has(JSON.stringify(input))), name];
  }
  return result;
}

/** 📥️ Projects source and compiler input ownership independently of target orchestration. The named input `cargoToolchain` of a Rust project is generated here (raw tool files plus the crate's resolution marker, which only a persisted graph carries), never authored: an authored definition of it is replaced; a persisted graph also refreshes the crate's resolution receipts. */
export async function inferProjectInputs(json, root, workspaceRoot, facts, scripts, context) {
  const { POLICY, TAXONOMY, LIBRARY_ROOT, SCRIPT_BASENAME, cargoSourceInputs, goManifest, buildPath, relativeScriptInputs, closureOf, resolveOutputPath, exampleCollectionInputs, workspaceNegationClosed, declaredSourceInputs, owned } = context;
  const nativeRoot = json.metadata?.nativeRoot ?? root, nativeManifest=cargoManifestInputV1(nativeRoot);
  const tools = ["javascript"];
  if (existsSync(join(workspaceRoot, root, "Cargo.toml")) || json.targets?.wasm) tools.push("cargo");
  if (json.targets?.wasm || json.targets?.["extension-package"] || (tools.includes("cargo") && json.targets?.package)) tools.push("wasm");
  if (goManifest(root, workspaceRoot)) tools.push("go");
  const workspaceProject = root === "." || root === "";
  if (!workspaceProject && existsSync(join(workspaceRoot, root, "pyproject.toml"))) tools.push("python");
  if (readdirSync(join(workspaceRoot, root)).some((file) => /\.[cfv]sproj$/.test(file))) tools.push("dotnet");
  if (!workspaceProject && existsSync(join(workspaceRoot, root, "CMakeLists.txt"))) tools.push("cmake");
  for (const tool of toolchainsActivatedByV1(json.targets, POLICY.toolchains)) if (!tools.includes(tool)) tools.push(tool);
  const nativeSources = tools.includes("cargo") ? cargoSourceInputs(nativeRoot, workspaceRoot, facts, false) : undefined;
  const nativeTests = tools.includes("cargo") ? cargoSourceInputs(nativeRoot, workspaceRoot, facts, true) : undefined;
  const runner = buildPath(relative(workspaceRoot, LIBRARY_ROOT));
  const inputs = [
    "{projectRoot}/**/*",
    { runtime: 'node -p "process.platform.concat(process.arch)"' },
  ];
  const owner = ownerOfProjectV1(root, TAXONOMY.testDeliveryScopeDirectoryNames), ownerView = owner === root ? undefined : ownerViewV1(owner, POLICY.ownerViews);
  let ownerPrivate = [];
  if (owner !== root) {
    const extensions = tools.includes("cargo") ? "{rs,toml,json,semio,wit,wgsl,glsl,h,c,cpp,ts,tsx,js,jsx,mjs,cjs,css,scss,html,svg,sql}" : tools.includes("go") ? "{go,mod,sum,json,ts}" : tools.includes("dotnet") ? "{cs,fs,vb,csproj,fsproj,vbproj,props,targets,resx,json}" : tools.includes("python") ? "{py,pyi,toml,json}" : "{ts,tsx,js,jsx,mjs,cjs,json,css,scss,html,svg,wit,sql}";
    const native = nativeTests;
    const ownerExtensions = native ? "{json,semio,wit,wgsl,glsl,h,c,cpp,ts,tsx,js,jsx,mjs,cjs,css,scss,html,svg,sql}" : extensions;
    let ownerTree = [`{workspaceRoot}/${owner}/**/*.${ownerExtensions}`];
    if (ownerView) {
      const split = ownerTreeGlobsV1(owner, ownerExtensions, ownerView.private, readdirSync(join(workspaceRoot, owner), { withFileTypes: true }).filter((entry) => !isOpaqueSourcePathV1(entry.name) && !POLICY.generatedDirectories.includes(entry.name)).map((entry) => ({ name: entry.name, directory: entry.isDirectory() })));
      ownerTree = split.shared;
      ownerPrivate = split.private;
    }
    inputs.push(...(native ? [...native, ...ownerTree] : ownerTree));
  }
  for (const tool of tools) {
    const contract = POLICY.toolchains[tool];
    inputs.push(...contract.files.map((file) => `{workspaceRoot}/${file}`));
    inputs.push(...contract.environment.map((env) => ({ env })));
    inputs.push(...contract.commands.map((runtime) => ({ runtime: tool === "python" ? `${runtime} ${JSON.stringify(root)}` : runtime })));
  }
  for (const path of POLICY.runtimeStateDirectories ?? []) inputs.push(`!{workspaceRoot}/${path}/**/*`);
  for (const directory of POLICY.generatedDirectories) {
    inputs.push(`!{projectRoot}/**/${directory}/**/*`);
    if (owner !== root) inputs.push(`!{workspaceRoot}/${owner}/**/${directory}/**/*`);
  }
  inputs.push(...opaqueSourceInputExclusionsV1("{projectRoot}"), ...(owner !== root ? opaqueSourceInputExclusionsV1(`{workspaceRoot}/${owner}`) : []));
  if (owner !== runner) inputs.push(`!{workspaceRoot}/${runner}/**/🧪️tests/**/*`);
  const examples = [...exampleCollectionInputs("{projectRoot}"), ...exampleCollectionInputs("{workspaceRoot}")];
  const production = ["!{projectRoot}/**/🧪️tests/**/*", ...examples, "!{projectRoot}/**/*.feature", "!{projectRoot}/**/*.stories.{ts,tsx}"];
  if (owner !== root) production.push(`!{workspaceRoot}/${owner}/**/🧪️tests/**/*`);
  const declarations = json.namedInputs ?? {}, exclusions = [];
  const native = (sources, productionOnly = false) => !tools.includes("cargo") ? ["production"] : [...new Set(sources ? [`{workspaceRoot}/${nativeManifest}`, ...sources] : ["{projectRoot}/**/*", ...(owner !== root ? [`{workspaceRoot}/${owner}/**/*`] : [])]), ...(productionOnly ? ["!{projectRoot}/**/🧪️tests/**/*", ...examples, ...(owner !== root ? [`!{workspaceRoot}/${owner}/**/🧪️tests/**/*`] : [])] : []), ...POLICY.generatedDirectories.flatMap((directory) => [`!{projectRoot}/**/${directory}/**/*`, ...(owner !== root ? [`!{workspaceRoot}/${owner}/**/${directory}/**/*`] : [])]), ...opaqueSourceInputExclusionsV1("{projectRoot}"),...(owner !== root ? opaqueSourceInputExclusionsV1(`{workspaceRoot}/${owner}`) : []),...exclusions];
  const artifactTypeScript = json.tags?.includes("role:artifact") && json.tags.includes("language:typescript") && owner !== root && existsSync(join(workspaceRoot, root, SCRIPT_BASENAME));
  const artifactSource = join(workspaceRoot, owner, "🟦️.ts");
  const artifactSources = artifactTypeScript ? await closureOf([artifactSource], ["{projectRoot}/package.json"], "artifact-sources") : [];
  const javascript = POLICY.toolchains.javascript;
  const artifactCommandSources = artifactTypeScript ? await closureOf([join(workspaceRoot, root, SCRIPT_BASENAME)], [`{workspaceRoot}/${javascriptManagerV1.scopeConfigName}`, { externalDependencies: ["typescript"] }, ...javascript.environment.map((env) => ({ env })), ...javascript.commands.map((runtime) => ({ runtime })), { runtime: 'node -p "process.platform.concat(process.arch)"' }], "artifact-command") : [];
  const cargoManifest = existsSync(join(workspaceRoot, nativeManifest)) ? nativeManifest : undefined, persisted = context.sourceRepresentation !== "source";
  if (persisted && cargoManifest && tools.includes("cargo")) await warmCargoResolutionV1(workspaceRoot, scripts, cargoManifest, context);
  const cargoToolchain = tools.includes("cargo") ? [...POLICY.toolchains.cargo.files.map((file) => `{workspaceRoot}/${file}`), ...(persisted && cargoManifest ? [cargoLockInput(cargoManifest, workspaceRoot)] : [])] : undefined;
  const groups = (sourceContracts) => ({ ...declarations, ...sourceContracts, ...(cargoToolchain ? { cargoToolchain } : {}), ...(ownerPrivate.length ? { ownerPrivate } : {}), default: [...inputs, ...(declarations.default ?? []), ...exclusions], production: [...inputs, ...(declarations.default ?? []), ...exclusions, ...production, ...(declarations.production ?? [])], nativeSources: workspaceNegationClosed([...native(nativeSources, true), ...(declarations.nativeSources ?? [])]), ...(tools.includes("cargo") ? { nativeInterface: workspaceNegationClosed([...native(nativeSources, true), ...(declarations.nativeSources ?? [])]) } : {}), nativeTestSources: workspaceNegationClosed([...native(nativeTests), ...(declarations.nativeSources ?? []), ...(declarations.nativeTestSources ?? [])]), ...(artifactTypeScript ? { artifactSources: [...artifactSources, ...exclusions, ...(declarations.artifactSources ?? [])], artifactCommandSources: [...artifactCommandSources, ...(declarations.artifactCommandSources ?? [])] } : {}) });
  const sourceContracts = await declaredSourceInputs(json, workspaceRoot, Object.fromEntries(Object.entries(groups({})).map(([name, inputs]) => [name, inputs.filter(item => !(item !== null && typeof item === "object" && typeof item.closureRef === "string"))])));
  const sourceScopes = [...inputs, ...Object.values(declarations).flat(), ...Object.values(sourceContracts).flat(), ...(nativeSources ?? []), ...(nativeTests ?? [])];
  for (const target of Object.values(json.targets ?? {})) for (const output of target.outputs ?? []) {
    const absolute = resolveOutputPath(output, root, workspaceRoot);
    if (!absolute) continue;
    const path = buildPath(relative(workspaceRoot, absolute));
    if (path === "" || path.startsWith("../")) throw new Error(`Invalid output ownership for ${json.name}: ${output}`);
    if (!sourceOutputOverlaps(path, sourceScopes, root)) continue;
    if (isOpaqueSourcePathV1(path) || (owned(path, root) || owned(path, owner)) && path.split("/").some(part => POLICY.generatedDirectories.includes(part))) continue;
    exclusions.push(`!{workspaceRoot}/${path}`, `!{workspaceRoot}/${path}/**/*`);
    if (owned(path, root)) {
      const local = buildPath(relative(join(workspaceRoot, root), absolute));
      exclusions.push(`!{projectRoot}/${local}`, `!{projectRoot}/${local}/**/*`);
    }
  }
  if (owner !== root && tools.includes("cargo")) {
    for (const glob of POLICY.ephemeralOwnerGlobs ?? []) {
      exclusions.push(`!{workspaceRoot}/${owner}/${glob}`, `!{workspaceRoot}/${owner}/${glob}/**/*`);
    }
  }
  const named = Object.entries(groups(sourceContracts)), symbolic = named.filter(([, inputs]) => inputs.some(item => item !== null && typeof item === "object" && typeof item.closureRef === "string"));
  const interned = internProjectInputGroups(Object.fromEntries(named.filter(([name]) => !symbolic.some(([other]) => other === name)).map(([name, inputs]) => [name, context.sourceRepresentation === "source" ? deduplicateProjectInputs(inputs, root) : compactSourceInputs(deduplicateProjectInputs(inputs, root), workspaceRoot, root, name === "nativeInterface" ? "interface" : "bytes")])));
  return Object.assign(interned, Object.fromEntries(symbolic));
}

