import {lstat, mkdir, open, realpath} from "node:fs/promises";
import {constants} from "node:fs";
import {dirname, isAbsolute, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import roster from "./acceptance-input-roster-1217.json" with {type:"json"};
import {verifyReviewedAcceptanceInputsV1} from "./acceptance-input.mjs";
import {preflightConnectedOverlayV1} from "./connected-overlay-preflight.ts";

const source = dirname(fileURLToPath(import.meta.url));
const selection = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END";
const same = (a,b) => a.dev === b.dev && a.ino === b.ino && a.size === b.size && a.mtimeNs === b.mtimeNs && a.ctimeNs === b.ctimeNs;

/** 🧷️ Stages reviewed ticket inputs only inside a caller-owned execution scope. */
export async function withConnectedTicketInputsV1(withScope, consume) {
 if (typeof withScope !== "function" || typeof consume !== "function") throw Error("Owned scope and consumer required");
 return withScope(async ({origin, runtimeRoot, stagingRoot, recheck}) => {
  if (![origin,runtimeRoot,stagingRoot].every(root => typeof root === "string" && isAbsolute(root) && resolve(root) === root) || new Set([origin,runtimeRoot,stagingRoot]).size !== 3 || typeof recheck !== "function") throw Error("Distinct owned execution roots required");
  if (await realpath(origin) !== origin || await realpath(runtimeRoot) !== runtimeRoot || await realpath(stagingRoot) !== stagingRoot || source !== join(runtimeRoot, selection)) throw Error("Matched physical owned execution roots required");
  const input = join(origin, selection);
  const target = join(stagingRoot, selection);
  const output = join(input, "🗑️generated");
  await recheck();
  const outputIdentity = await lstat(output, {bigint:true});
  if (!outputIdentity.isDirectory() || outputIdentity.isSymbolicLink() || await realpath(output) !== output) throw Error("Physical ticket output root required");
  const recheckOutput = async () => {
   await recheck();
   const current = await lstat(output, {bigint:true});
   if (!current.isDirectory() || current.isSymbolicLink() || current.dev !== outputIdentity.dev || current.ino !== outputIdentity.ino || await realpath(output) !== output) throw Error("Ticket output root changed");
  };
  if (await realpath(input) !== input) throw Error("Physical ticket input root required");
  await mkdir(dirname(target), {recursive:true});
  await mkdir(target);
  if (await realpath(target) !== target) throw Error("Physical ticket staging root required");
  for (const name of roster.ticketInputs) {
   if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(name) || name.endsWith(".") || join(input,name).length > 256 || join(target,name).length > 256) throw Error("Reviewed bounded input name required");
   const path=join(input,name), before=await lstat(path,{bigint:true});
   if (!before.isFile() || before.isSymbolicLink() || before.nlink!==1n || before.size>2097152n) throw Error("Bounded regular input required");
   const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
   try {
    if (!same(before,await file.stat({bigint:true}))) throw Error("Input changed");
    const bytes=await file.readFile();
    if (!same(before,await file.stat({bigint:true})) || !same(before,await lstat(path,{bigint:true}))) throw Error("Input changed");
    const destination=await open(join(target,name),"wx");
    try { await destination.writeFile(bytes); } finally { await destination.close(); }
   } finally { await file.close(); }
  }
  await preflightConnectedOverlayV1(true, () => verifyReviewedAcceptanceInputsV1(input, target), recheckOutput);
  const result = await consume({ticket:target, output, recheck:recheckOutput});
  await recheckOutput();
  return result;
 });
}
