import { AsyncLocalStorage } from "node:async_hooks";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const POLICY = schema.definitions.Policy.const;
const scope = new AsyncLocalStorage();
const trackers = new WeakMap();

const SELECTIONS = Object.freeze({
  "owned-by": (contract, root) => contract.ownership === "owned" && contract.ownerPath === root,
  "native-consumed-by": (contract, roots) => Array.isArray(contract.nativeConsumers) && contract.nativeConsumers.some(path => roots.includes(path)),
  "outputs-owned-by": (contract, root) => contract.ownership === "owned" && (contract.ownerPath === root || (contract.outputRoots ?? []).some(output => (output.producer ?? contract).ownerPath === root)),
  "targets-of-project": (contract, project) => [contract.target, contract.previewTarget, contract.checkTarget].some(target => typeof target === "string" && target.startsWith(`${project}:`)),
  "ignored-output-at": (contract, path) => contract.ownership === "owned" && (contract.outputRoots ?? []).some(output => output.inclusion === "ignored" && output.path === path),
});

const selectedKeys = (contracts, name, argument) => Object.keys(contracts).filter(key => contracts[key] !== null && typeof contracts[key] === "object" && SELECTIONS[name](contracts[key], argument));

/** 📜️ The name under which the generator contracts travel as a `global` row. */
export const GENERATOR_CONTRACTS_FACT_V1 = POLICY.name;

/** 🔭️ A view of the generator contracts that tells `onRead(segments, fact)` every primitive an inference reads of them (the property path and the value; `{absentMarker: true}` for an absent property), every listing of keys (`keysMarker`, the keys) and every `in` probe (`hasPrefix` + name, the answer), deep through the nested objects, and keeps them as a tree: the owner that filters the contracts by its root reads the fields its filter needs of every contract and the rest only of the contracts that concern it, so what it read is exactly what its result depends on. Identity of the nested views is stable (one view per object).
 * @see ./🧬️schema/🔣️.json */
export function trackGeneratorContractsV1(contracts, onRead = () => {}) {
  const tree = {}, views = new WeakMap();
  const nodeOf = path => { let node = tree; for (const key of path) { if (node[key] === undefined || node[key] === null || typeof node[key] !== "object") node[key] = {}; node = node[key]; } return node; };
  const note = (path, key, fact) => { nodeOf(path)[key] = fact; onRead([...path, key], fact); };
  const wrap = (target, path) => {
    const known = views.get(target);
    if (known !== undefined) return known;
    const view = new Proxy(target, {
      get(object, key, receiver) {
        const value = Reflect.get(object, key, receiver);
        if (typeof key !== "string" || typeof value === "function") return value;
        if (value !== null && typeof value === "object") return wrap(value, [...path, key]);
        note(path, key, value === undefined ? { [POLICY.absentMarker]: true } : value);
        return value;
      },
      has(object, key) { const held = Reflect.has(object, key); if (typeof key === "string") note(path, POLICY.hasPrefix + key, held); return held; },
      ownKeys(object) { const keys = Reflect.ownKeys(object); note(path, POLICY.keysMarker, keys.filter(key => typeof key === "string")); return keys; },
    });
    views.set(target, view);
    return view;
  };
  const view = wrap(contracts, []);
  trackers.set(view, { raw: contracts, note: (key, fact) => note([], key, fact) });
  return Object.freeze({ view, tree: () => tree });
}

/** ✅️ Whether one read (the property path `segments` of the contracts and the `fact` that was read there) has the same answer in `contracts`.
 * @see ./🧪️tests/🟦️.ts */
export function generatorContractReadHoldsV1(contracts, segments, fact) {
  if (!Array.isArray(segments) || segments.length === 0) return false;
  let target = contracts;
  for (const key of segments.slice(0, -1)) { if (target === null || typeof target !== "object") return false; target = target[key]; }
  if (target === null || typeof target !== "object") return false;
  const last = segments.at(-1);
  if (segments.length === 1 && last.startsWith(POLICY.selectionPrefix)) {
    const [name, argument] = last.slice(POLICY.selectionPrefix.length).split(POLICY.selectionSeparator);
    return Object.hasOwn(SELECTIONS, name) && JSON.stringify(selectedKeys(contracts, name, JSON.parse(argument))) === JSON.stringify(fact);
  }
  if (last === POLICY.keysMarker) return JSON.stringify(Reflect.ownKeys(target).filter(item => typeof item === "string")) === JSON.stringify(fact);
  if (last.startsWith(POLICY.hasPrefix)) return Reflect.has(target, last.slice(POLICY.hasPrefix.length)) === fact;
  const actual = target[last];
  return fact !== null && typeof fact === "object" && POLICY.absentMarker in fact ? actual === undefined : actual === fact;
}

/** 🎯️ The contracts that one named selection (`SELECTIONS`: which contracts concern an owner root, a native consumer root, a project or an output path) picks, in contract order. A tracked view records ONLY the answer (the names of the picked contracts) next to the fields of the picked contracts the caller then reads, never the listing of every contract: adding, removing or editing a contract the selection does not pick keeps the record valid, one it picks invalidates it. An untracked view is filtered directly.
 * @see ./🧪️tests/🟦️.ts */
export function selectGeneratorContractsV1(contracts, selection, argument) {
  if (!Object.hasOwn(SELECTIONS, selection)) throw refuseBuildV1("invalid","graph.unknown-generator-contract-selection",{selection:String(selection)});
  const tracker = trackers.get(contracts);
  if (tracker === undefined) return Object.values(contracts).filter(contract => contract !== null && typeof contract === "object" && SELECTIONS[selection](contract, argument));
  const keys = selectedKeys(tracker.raw, selection, argument);
  noteSelection(tracker, selection, argument, keys);
  return keys.map(key => contracts[key]);
}

const noteSelection = (tracker, selection, argument, keys) => tracker.note(POLICY.selectionPrefix + selection + POLICY.selectionSeparator + JSON.stringify(argument), keys);

/** 🏭️ Scans the current contracts once for one generated import's possible paths, reporting each answer only when the resolver asks for it. */
export function selectIgnoredOutputContractsV1(contracts, paths) {
  const tracker = trackers.get(contracts), raw = tracker?.raw ?? contracts;
  const matches = new Map(), candidates = new Set(paths);
  for (const [key, contract] of Object.entries(raw)) {
    if (contract === null || typeof contract !== "object" || contract.ownership !== "owned") continue;
    for (const output of contract.outputRoots ?? []) {
      if (output.inclusion !== "ignored" || !candidates.has(output.path)) continue;
      const keys = matches.get(output.path);
      if (keys === undefined) matches.set(output.path, [key]);
      else if (keys.at(-1) !== key) keys.push(key);
    }
  }
  return path => {
    const keys = matches.get(path) ?? [];
    if (tracker !== undefined) noteSelection(tracker, "ignored-output-at", path, keys);
    return keys.map(key => contracts[key]);
  };
}

/** ✅️ Whether everything an inference read of the contracts (a ReadsTree) has the same answer in `contracts`. */
export function generatorContractReadsHoldV1(contracts, tree) {
  const leaves = (node, path) => Object.entries(node).flatMap(([key, value]) => value !== null && typeof value === "object" && !Array.isArray(value) && !(POLICY.absentMarker in value) ? leaves(value, [...path, key]) : [[[...path, key], value]]);
  return tree !== null && typeof tree === "object" && leaves(tree, []).every(([segments, fact]) => generatorContractReadHoldsV1(contracts, segments, fact));
}

/** 🧭️ Runs `work` with `contracts` as the contracts that generated-output lookups of this asynchronous scope consult. */
export function withGeneratorContractsScopeV1(contracts, work) { return scope.run(contracts, work); }

/** 🧭️ The contracts of the running scope, `fallback` outside any. */
export function generatorContractsInScopeV1(fallback) { return scope.getStore() ?? fallback; }

/** 🔑️ The head of an owner record key: the facts that are shared by every owner of a read and that no row carries (the registry providers, the Cargo command inputs of a native owner, the native or pipeline closure of the owner), then the reference format; nothing about the generator contracts (their reads are a row) and nothing about the kind of read (a whole read and a selected read of one owner key it alike).
 * @see ./🧪️tests/🟦️.ts */
export function ownerRecordHeadV1({ registryDigest, commandRevision, late }, { native, pipeline, assemblyAuthority }) {
  return [registryDigest, native ? commandRevision : null, native || pipeline ? assemblyAuthority : null, ...(late ? [POLICY.referencesMarker] : [])];
}
