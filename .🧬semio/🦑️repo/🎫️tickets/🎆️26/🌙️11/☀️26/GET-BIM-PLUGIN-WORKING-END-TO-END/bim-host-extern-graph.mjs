import assert from "node:assert/strict";

const sha256 = /^[0-9a-f]{64}$/u;
const normalize = path => path.replaceAll("\\", "/");
function absolute(path) {
  if (typeof path !== "string" || path.includes("\0")) return;
  const result = normalize(path);
  const local = result.replace(/^[a-zA-Z]:\//u, "/");
  if (!local.startsWith("/") || local.slice(1).split("/").some(part => !part || part === "." || part === "..")) return;
  return result;
}

export function proveBimHostCompilerInputsV1(receipt, sourceRoot, componentSha, hostPins) {
  assert.ok(hostPins instanceof Map && hostPins.size > 0);
  const {wasmInputs, ...hostProof} = proveBimCompilerInputsV1(receipt, sourceRoot, componentSha, hostPins, new Map());
  return hostProof;
}

export function proveBimCompilerInputsV1(receipt, sourceRoot, componentSha, hostPins, wasmPins) {
  assert.equal(receipt.schema, "semio.cargo.provenance-receipt/v1");
  assert.equal(receipt.cwd, sourceRoot);
  assert.equal(receipt.status, 0);
  assert.equal(receipt.cancelled, false);
  assert.match(componentSha, sha256);
  assert.ok(hostPins instanceof Map && wasmPins instanceof Map && hostPins.size + wasmPins.size > 0);
  const root = absolute(sourceRoot);
  assert.ok(root, "Absolute compiler source root required");
  const string = index => Number.isSafeInteger(index) && index >= 0 ? receipt.strings[index] : undefined;
  const outputOwners = new Map(), components = [];
  for (const [index, unit] of receipt.units.entries()) {
    if (unit.message?.reason !== "compiler-artifact") continue;
    const files = new Set((unit.message.filenames ?? []).map(absolute).filter(Boolean));
    for (const artifact of unit.artifacts) {
      const file = absolute(string(artifact.path)), digest = artifact.sha256;
      if (!file || !files.has(file) || !sha256.test(digest ?? "")) continue;
      const key = file + "\0" + digest;
      const owners = outputOwners.get(key) ?? [];
      owners.push(index);
      outputOwners.set(key, owners);
      if (unit.message.target?.name === "semio_hub_bim_component" && file.includes("/wasm32-wasip2/") && file.endsWith("/semio_hub_bim_component.wasm") && digest === componentSha && (artifact.stagedSha256 === undefined || artifact.stagedSha256 === digest)) components.push(index);
    }
  }
  assert.equal(components.length, 1, "The raw BIM component must have exactly one compiler owner");
  const wanted = new Map();
  for (const [platform, pins] of [["host", hostPins], ["WASM", wasmPins]]) {
    for (const [path, digest] of pins) {
      assert.match(digest, sha256);
      const absolutePath = absolute(root + "/" + path);
      assert.ok(absolutePath && !wanted.has(absolutePath), "Unsafe or duplicate compiler source pin");
      wanted.set(absolutePath, {platform, path, digest, matches: new Set()});
    }
  }
  const pending = [components[0]], visited = new Set(pending);
  while (pending.length) {
    const index = pending.pop(), unit = receipt.units[index];
    const platform = (unit.message.filenames ?? []).some(file => normalize(file).includes("/wasm32-wasip2/")) ? "WASM" : "host";
    for (const input of unit.inputs) {
      const row = receipt.inputs[input];
      if (!row || row[1] !== "file") continue;
      const pin = wanted.get(absolute(string(row[0])));
      if (pin?.platform === platform) pin.matches.add(row[2]);
    }
    for (const arg of unit.externs ?? []) {
      const file = absolute(string(arg.path)), name = string(arg.name);
      if (!file || !name || !sha256.test(arg.sha256 ?? "")) continue;
      const owners = outputOwners.get(file + "\0" + arg.sha256);
      if (owners?.length !== 1 || visited.has(owners[0])) continue;
      visited.add(owners[0]);
      pending.push(owners[0]);
    }
  }
  for (const {platform,path,digest,matches} of wanted.values()) assert.ok(matches.size === 1 && matches.has(digest), "No unique exact " + platform + " input on the BIM component extern chain: " + path);
  return {componentUnit: components[0], hostInputs: hostPins.size, wasmInputs: wasmPins.size, reachedUnits: visited.size};
}
