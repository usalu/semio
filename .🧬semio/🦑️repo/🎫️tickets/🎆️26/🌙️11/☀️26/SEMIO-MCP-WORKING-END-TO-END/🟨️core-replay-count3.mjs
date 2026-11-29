import { readFileSync } from "node:fs";

const [, , wasmPath, exportsPath, logPath, stopAfterArg] = process.argv;
const names = JSON.parse(readFileSync(exportsPath, "utf8"));
const lines = readFileSync(logPath, "utf8").split("\n").filter(Boolean);
const module = await WebAssembly.compile(readFileSync(wasmPath));
let cursor = 0;
let expected = null;
let importIndex = 0;
let divergence = null;
let clock = 1_000_000n;
let instanceRef;
const memory = () => instanceRef.exports.memory;
const value = (text) => {
  const [type, raw] = text.split(":");
  return type === "i64" ? BigInt(raw) : Number(raw);
};
const values = (text) => (text === "" ? [] : text.split(",").map(value));
const same = (left, right) => left.length === right.length && left.every((item, index) => item === right[index]);
const imports = {};
for (const { module: ns, name } of WebAssembly.Module.imports(module)) {
  imports[ns] ??= {};
  const fullKey = `${ns}#${name}`;
  imports[ns][name] = (...args) => {
    const line = lines[cursor];
    importIndex += 1;
    if (cursor >= lines.length) {
      const view = new DataView(memory().buffer);
      if (name === "operation-clock-us") { view.setUint32(args[1], 1, true); view.setBigUint64(args[1] + 8, (clock += 100n), true); }
      if (fullKey.endsWith("monotonic-clock@0.2.0#now")) return (clock += 100n) * 1000n;
      if (name === "now-ms") return 1795870738794n;
      if (name === "operation-finish") return 0;
      return undefined;
    }
    if (!line?.startsWith("I ")) {
      divergence ??= `import ${ns}#${name} #${importIndex} called but the interpreter log has ${line?.slice(0, 80) ?? "nothing"} at line ${cursor}`;
      return 0;
    }
    const [, key, rest] = /^I (\S+) (.*)$/.exec(line);
    const [argsText, resultText] = rest.split(" -> ");
    const wanted = values(argsText);
    if (key !== `${ns}#${name}` || !same(wanted.map(String), args.map(String))) {
      divergence ??= `import #${importIndex} line ${cursor}: V8 ${ns}#${name}(${args.join(",")}) vs interpreter ${key}(${argsText})`;
    }
    cursor += 1;
    const view = new DataView(memory().buffer);
    if (name === "operation-clock-us") { view.setUint32(args[1], 1, true); view.setBigUint64(args[1] + 8, (clock += 100n), true); }
    else if (name === "operation-begin") { view.setUint32(args[0], 0, true); view.setBigUint64(args[0] + 8, 1n << 30n, true); }
    else if (name === "get-environment") { view.setBigUint64(args[0], 0n, true); }
    else if (name === "insecure-seed") { view.setBigUint64(args[0], 0x1234567n, true); view.setBigUint64(args[0] + 8, 0x7654321n, true); }
    else if (ns.includes("wall-clock")) { view.setBigUint64(args[0], 1795870738n, true); view.setUint32(args[0] + 8, 0, true); }
    const results = values(resultText ?? "");
    return results.length ? results[0] : undefined;
  };
}
const instance = await WebAssembly.instantiate(module, imports);
instanceRef = instance;
const exports = instance.exports;
const mem = exports.memory;
exports.semio_owned_prepare_actor_v1();
console.log("[DEBUG] prepared, pages", mem.buffer.byteLength / 65536);
const stopAfter = Number(stopAfterArg ?? Infinity);
let calls = 0;
let lastPoll, lastDealloc;
const started = Date.now();
while (cursor < lines.length && calls < stopAfter) {
  const line = lines[cursor];
  if (line.startsWith("I ")) {
    divergence ??= `unconsumed import line ${cursor}: ${line.slice(0, 120)}`;
    console.log("[DEBUG] DIVERGENCE", divergence);
    break;
  }
  const [, fn, argsText] = /^E (\d+) ?(.*)$/.exec(line);
  cursor += 1;
  if (lines[cursor]?.startsWith("B ")) {
    const hex = lines[cursor].slice(2);
    const pointer = Number(values(argsText)[0]) >>> 0;
    const bytes = Uint8Array.from(hex.match(/../g) ?? [], (pair) => Number.parseInt(pair, 16));
    new Uint8Array(mem.buffer).set(bytes, pointer);
    cursor += 1;
  }
  if (process.env.SKIP_OUTPUT_DEALLOC && fn === "79949") { const [, length] = values(argsText); if (length >= 740 && length <= 760) { console.log(`[DEBUG] skipped output dealloc ${argsText}`); continue; } }
  calls += 1;
  const name = names[fn];
  const before = mem.buffer.byteLength / 65536;
  try {
    if (name === "semio_owned_poll_v1") lastPoll = values(argsText); if (name === "semio_owned_dealloc_v1") lastDealloc = values(argsText);
    const cm = exports.counts; const track = name !== "semio_owned_dealloc_v1";
    const snap = track ? new Uint32Array(cm.buffer.slice(0, 4 * 250000)) : null;
    const result = exports[name](...values(argsText));
    if (track) { const now = new Uint32Array(cm.buffer, 0, 250000); const acc = ((globalThis.__acc ??= {})[name] ??= new Float64Array(250000)); let sum = 0; for (let k = 0; k < 250000; k++) { const dd = (now[k] - snap[k]) >>> 0; acc[k] += dd; sum += dd; } (globalThis.__per ??= []).push([name, argsText.split(",")[1], sum]); if (name === "semio_owned_poll_v1") { (globalThis.__polls ??= []).push(sum); if (sum > 3000 && sum < 5000 && !globalThis.__one) globalThis.__one = Array.from(now.map((v, k) => (v - snap[k]) >>> 0)).slice(0, 246460); } }

  } catch (error) {
    console.log(`[DEBUG] call ${calls} ${name} TRAP ${String(error)} at import ${importIndex} line ${cursor} of ${lines.length}`);
    break;
  }
  if (divergence) {
    console.log("[DEBUG] DIVERGENCE", divergence);
    break;
  }
}
for (let cycle = 0; !divergence && lastPoll && cycle < Number(process.env.FREE_CYCLES ?? 0); cycle++) {
  lastPoll[2] += 800n;
  try {
    const result = exports.semio_owned_poll_v1(...lastPoll);
    exports.semio_owned_dealloc_v1(...lastDealloc);
    if (cycle % 200 === 0) console.log(`[DEBUG] free cycle ${cycle} -> ${result} pages ${mem.buffer.byteLength / 65536} ${Date.now() - started} ms`);
  } catch (error) {
    console.log(`[DEBUG] free cycle ${cycle} TRAP ${String(error)} pages ${mem.buffer.byteLength / 65536}`);
    break;
  }
}
console.log("[DEBUG] done lines", cursor, "of", lines.length, "imports", importIndex, "ms", Date.now() - started);

import { writeFileSync } from "node:fs";
const total = new Uint32Array(exports.counts.buffer, 0, 250000);
const out = { total: Array.from(total), parts: Object.fromEntries(Object.entries(globalThis.__acc ?? {}).map(([k, v]) => [k, Array.from(v)])) };
writeFileSync("counts.json", JSON.stringify(out));

writeFileSync("percall.json", JSON.stringify(globalThis.__per));

writeFileSync("onecall-poll.json", JSON.stringify(globalThis.__one));

writeFileSync("pollsums.json", JSON.stringify(globalThis.__polls));
