import { createHash } from "node:crypto";
import { spawn, type ChildProcessByStdio } from "node:child_process";
import type { Readable, Writable } from "node:stream";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { createInterface } from "node:readline";
import { decodeCargoProvenanceV1, type CargoProvenanceV1 } from "@semio-tech/process/native-receipt";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { retainedPdfCustody, validatePdfCustody, validatePrerequisiteCustody } from "./pdf-custody.ts";

export const pdfPackages = ["stdio-pdf", "stdio-pdf-1-4", "stdio-pdf-1-7-editors", "stdio-pdf-1-7-viewers"].map(name => `semio-hub-${name}-component`);
export const prerequisitePackages = ["space", "stdio"].map(name => `semio-hub-${name}-component`);
export const connectedPackages = [...pdfPackages, ...prerequisitePackages];
type ComponentRoster = "pdf" | "connected" | "prerequisites";
function packagesFor(roster: ComponentRoster): readonly string[] {
 if (roster === "pdf") return pdfPackages;
 if (roster === "connected") return connectedPackages;
 if (roster === "prerequisites") return prerequisitePackages;
 throw Error("Expected PDF, connected or prerequisite component roster");
}
const root = findWorkspaceRoot(import.meta.dir);
const hashText = (text: string) => createHash("sha256").update(text).digest("hex");
const object = (value: unknown): Record<string, unknown> | undefined => value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : undefined;
const digestPattern = /^[a-f0-9]{64}$/u;

async function hash(path: string): Promise<string> {
 const digest = createHash("sha256");
 for await (const chunk of createReadStream(path)) digest.update(chunk);
 return digest.digest("hex");
}

function inside(root: string, path: string): boolean {
 const rest = relative(root, path);
 return rest !== "" && rest !== ".." && !rest.startsWith(`..${sep}`) && !isAbsolute(rest);
}

function option(args: readonly string[], name: string): (string | undefined)[] {
 return args.flatMap((arg, i) => arg === name ? [args[i + 1]] : arg.startsWith(`${name}=`) ? [arg.slice(name.length + 1)] : []);
}

/** 🎚️ Reads the shared component profile and maps its prototype selectors to Cargo's dev session. */
export async function expectedProfileSelectors(roster: ComponentRoster = "pdf"): Promise<string[]> {
 const path = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts");
 const { renderCargoProfileConfigurationV1 } = await import(path);
 const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: "prototype", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: packagesFor(roster) }, "🌎️hub/Cargo.toml", "repository");
 return rendered.selectors.filter((row: string) => !row.startsWith("profile.prototype.inherits=")).map((row: string) => row.replace(/^profile\.prototype\./u, "profile.dev."));
}

/** 🔏️ Copies the exact compiler-observed component roster while its lane is held. */
export async function copyObservedPdf(observation: CargoProvenanceV1, repository: string, laneTarget: string, directory: string, roster: ComponentRoster = "pdf") {
 const requested = packagesFor(roster);
 const args = observation.args;
 const manifest = resolve(repository, "🌎️hub", "Cargo.toml");
 if (observation.status !== 0 || observation.cancelled || observation.command !== "build") throw Error("Successful compiler observation required");
 if (resolve(observation.manifest) !== manifest) throw Error("Hub manifest required");
 if (option(args, "--target").join() !== "wasm32-wasip2" || option(args, "--profile").join() !== "dev" || !args.includes("--lib") || args.includes("--release")) throw Error("Prototype component target and profile required");
 const packages = option(args, "-p");
 if (packages.length !== requested.length || new Set(packages).size !== requested.length || !requested.every(name => packages.includes(name))) throw Error("Exact PDF component packages required");
 const actualSelectors = option(args, "--config").filter((row): row is string => typeof row === "string" && row.startsWith("profile.dev."));
 const expected = await expectedProfileSelectors(roster);
 if (actualSelectors.length !== expected.length || expected.some(row => !actualSelectors.includes(row))) throw Error("Exact prototype component profile selectors required");
 const lane = await realpath(laneTarget);
 await mkdir(directory, { recursive: true });
 const files: { name: string; sha256: string }[] = [];
 const sources: { path: string; sha256: string }[] = [];
 for (const name of requested) {
  const target = name.replaceAll("-", "_"), filename = `${target}.wasm`;
  const units = observation.units.filter(unit => {
   const message = object(unit.message), entry = object(message?.target), profile = object(message?.profile);
   return typeof message?.package_id === "string" && message.package_id.includes(name) && entry?.name === target && Array.isArray(entry.kind) && entry.kind.includes("cdylib") && profile?.test === false;
  });
  const matches = units.flatMap(unit => unit.artifacts).filter(artifact => basename(artifact.path) === filename);
  if (!matches.length) throw Error(`Missing observed PDF component ${filename}`);
  for (const artifact of matches) {
   const path = await realpath(artifact.path);
   if (!inside(lane, path) || !path.split(/[\\/]/u).includes("wasm32-wasip2")) throw Error(`Artifact outside held target: ${filename}`);
   if (!artifact.sha256 || !digestPattern.test(artifact.sha256) || await hash(path) !== artifact.sha256) throw Error(`Compiler artifact mismatch: ${filename}`);
   sources.push({ path, sha256: artifact.sha256 });
  }
  if (new Set(matches.map(item => item.sha256)).size !== 1) throw Error(`Ambiguous compiler artifact: ${filename}`);
  const sha256 = matches[0]!.sha256!, destination = join(directory, filename);
  await copyFile(matches[0]!.path, destination);
  if (await hash(destination) !== sha256) throw Error(`Copied artifact mismatch: ${filename}`);
  files.push({ name: filename, sha256 });
 }
 for (const source of sources) if (await hash(source.path) !== source.sha256) throw Error("Compiler artifact changed during custody");
 return files;
}

/** 📦️ Runs graph-free Cargo capture and publishes custody only after the owned child exits cleanly. */
export async function captureNativePdf(repository: string, generated: string, repoCommand = "repo", launch: (command: string, args: string[], cwd: string) => ChildProcessByStdio<Writable, Readable, null> = (command, args, cwd) => spawn(command, args, { cwd, stdio: ["pipe", "pipe", "inherit"] }), roster: ComponentRoster = "pdf"): Promise<string> {
 const requested = packagesFor(roster);
 await mkdir(generated, { recursive: true });
 const directory = await mkdtemp(join(generated, "native-pdf-custody-"));
 const capturePath = join(directory, "capture.json"), manifest = join(repository, "🌎️hub", "Cargo.toml");
 const args = ["cargo", "--store=shared", "--configuration=prototype", `--capture=${capturePath}`, "--hold", "--", "build", "--manifest-path", manifest, ...requested.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "dev"];
 const child = launch(repoCommand, args, repository);
 const exit = new Promise<{ code: number | null; signal: NodeJS.Signals | null; error?: Error }>(done => {
  child.once("error", error => done({ code: null, signal: null, error }));
  child.once("exit", (code, signal) => done({ code, signal }));
 });
 const started = new Promise<Error | null>(done => { child.once("spawn", () => done(null)); child.once("error", error => done(error)); });
 let complete = false;
 const stop = () => { child.stdin.end(); child.kill("SIGTERM"); };
 process.once("SIGINT", stop); process.once("SIGTERM", stop);
 try {
  const startError = await started;
  if (startError) throw startError;
  let held: Record<string, unknown> | undefined;
  for await (const line of createInterface({ input: child.stdout })) {
   let value: Record<string, unknown> | undefined;
   try { value = object(JSON.parse(line)); } catch { process.stdout.write(`${line}\n`); continue; }
   if (value?.reason === "semio-cargo-held") { held = value; break; }
   process.stdout.write(`${line}\n`);
  }
  if (!held) { const result = await exit; throw result.error ?? Error("Cargo did not hold a successful lane"); }
  if (held.version !== 1 || held.status !== 0 || typeof held.lane !== "string" || !held.lane || typeof held.target !== "string" || typeof held.capture !== "string" || resolve(held.capture) !== capturePath) throw Error("Successful held native Cargo capture required");
  const captureText = await readFile(capturePath, "utf8"), capture = object(JSON.parse(captureText));
  const termination = object(capture?.exit), reference = object(capture?.receipt);
  if (capture?.schema !== "semio.cargo.capture/v1" || capture.version !== 1 || termination?.status !== 0 || termination.signal !== null) throw Error("Successful Cargo capture required");
  if (typeof reference?.path !== "string" || resolve(reference.path) !== `${capturePath}.receipt.json` || typeof reference.sha256 !== "string" || !digestPattern.test(reference.sha256)) throw Error("Cargo receipt reference required");
  const receiptText = await readFile(reference.path, "utf8"), receiptSha = hashText(receiptText);
  if (receiptSha !== reference.sha256) throw Error("Compiler receipt digest mismatch");
  const observation = decodeCargoProvenanceV1(receiptText);
  if (JSON.stringify(capture.command) !== JSON.stringify(observation.args)) throw Error("Capture and receipt command mismatch");
  const files = await copyObservedPdf(observation, repository, held.target, directory, roster);
  if (await readFile(capturePath, "utf8") !== captureText || await hash(reference.path) !== receiptSha) throw Error("Capture changed during custody");
  child.stdin.end();
  const ended = await exit;
  if (ended.error || ended.code !== 0 || ended.signal !== null) throw ended.error ?? Error("Native Cargo child did not exit cleanly");
  for (const file of files) if (await hash(join(directory, file.name)) !== file.sha256) throw Error("Custodied artifact changed after release");
  const receipt = { ...retainedPdfCustody(directory, receiptSha, files), sourceCut: "not-established" };
  if (roster === "prerequisites") validatePrerequisiteCustody(receipt);
  else validatePdfCustody(receipt);
  const result = join(directory, "receipt.json");
  await writeFile(result, `${JSON.stringify(receipt, null, 2)}\n`, { flag: "wx" });
  complete = true;
  return result;
 } finally {
  process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop);
  if (!complete) {
   child.stdin.end();
   if (child.exitCode === null && child.signalCode === null) child.kill("SIGTERM");
   await exit;
   await rm(directory, { recursive: true, force: true });
  }
 }
}

if (import.meta.main) {
 const args = process.argv.slice(2);
 if (args.length > 1 || (args[0] !== undefined && args[0] !== "--connected" && args[0] !== "--prerequisites")) throw Error("Expected no argument, --connected or --prerequisites");
 const roster = args[0] === "--connected" ? "connected" : args[0] === "--prerequisites" ? "prerequisites" : "pdf";
 process.stdout.write(`${await captureNativePdf(root, join(import.meta.dir, "🗑️generated"), "repo", undefined, roster)}\n`);
}
