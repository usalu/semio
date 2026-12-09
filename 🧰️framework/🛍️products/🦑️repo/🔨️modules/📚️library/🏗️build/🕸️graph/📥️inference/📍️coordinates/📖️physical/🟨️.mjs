import {dirname,join} from "node:path";
import {observedFs} from "../../../../👁️observation/🟨️.mjs";
import {pinnedAuthorityReadV1} from "../../../../📥️inputs/🔏️revision/🟨️.mjs";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

const {lstatSync,readFileSync}=observedFs;

/** 🏛️ Requires current real ancestors and a real leaf before an authority source is consumed. */
export function requirePhysicalSourceV1(path) {
  const ancestors = [];
  for (let directory = dirname(path); ; directory = dirname(directory)) { ancestors.push(directory); if (directory === dirname(directory)) break; }
  for (const directory of ancestors.reverse()) { const value = lstatSync(directory); if (!value.isDirectory() || value.isSymbolicLink()) throw refuseBuildV1("failed","graph.build-inference-requires-real-authority-ancestry",{directory:String(directory)}); }
  const value = lstatSync(path);
  if (!value.isFile() || value.isSymbolicLink()) throw refuseBuildV1("failed","graph.build-inference-requires-real-authority-file",{path:String(path)});
}

/** 📄️ Reads policy and implementation authority through current real ancestors and leaf. */
export function readPhysicalSource(path) {
  requirePhysicalSourceV1(path);
  return readFileSync(path);
}

/** 🧾️ Reads the pinned registry for inference, or the current physical registry when checking a native owner failure. */
export function readBuildOwnerRegistrySourceV1(workspaceRoot, policy) {
  const path=join(workspaceRoot,"📋️build-owners.json"),read=()=>readPhysicalSource(path).toString("utf8");
  return policy==="current"?read():pinnedAuthorityReadV1(path,read);
}
