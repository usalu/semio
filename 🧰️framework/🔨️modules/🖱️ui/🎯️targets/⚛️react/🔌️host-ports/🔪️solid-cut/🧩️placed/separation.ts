/** 🛡️ Preserves original linework only after a native separation proof. */
import * as THREE from "three";
import { MAX_EXACT_CUTTERS, MAX_EXACT_SOURCE_BYTES } from "../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { corroborateAssembly, type AssemblyCorroboration } from "../../assembly-corroboration/🟦️.ts";
import { analyticCutMesh, snapshotMesh } from "../../🧊️scene-objects/🟦️.ts";
import { verifySphereSource } from "../🌐️sphere-source/🟦️.ts";
import { verifyCylinderGeometry } from "../🪈️cylinder-source/🟦️.ts";
import { verifyBoxMesh } from "./box-bore.ts";
import { exactCutFraction } from "./exact-progress.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import type { PlacedCutModel, ProveExactSeparation } from "./🟦️.ts";

const MAX_SOURCE_BYTES = 4 << 20;
const MAX_ASSEMBLY_DISPLAY_BYTES = 64 << 20;

async function verify(source: PlacedCutModel, slices: Slices) {
  const kinds = [source.exactBox, source.cylinder, source.sphere].filter(Boolean);
  if (kinds.length !== 1 || source.polyhedron || source.cone || source.torus || !source.exactGlb) return;
  const primitive = kinds[0]!, frame = primitive.frame;
  frame.updateWorldMatrix(true, false);
  const matrix = frame.matrixWorld.clone(), m = matrix.elements;
  if (!m.every(Number.isFinite) || m[3] !== 0 || m[7] !== 0 || m[11] !== 0 || m[15] !== 1 || !(matrix.determinant() > 0)) return;
  const model = source.model;
  const mesh = await slices.drain(analyticCutMesh(model, frame));
  if (!mesh) return;
  if (source.exactBox && (!source.exactBox.size.every(value => Number.isSafeInteger(value) && value > 0) || !await slices.drain(verifyBoxMesh(mesh.object.geometry, source.exactBox.size)))) return;
  if (source.cylinder && !await slices.drain(verifyCylinderGeometry(mesh.object.geometry, source.cylinder.band))) return;
  if (source.sphere && !await slices.drain(verifySphereSource(source))) return;
  if (source.model !== model || !source.exactGlb) return;
  return {model, frame, matrix, mesh: mesh.object, geometry: mesh.object.geometry, material: mesh.material,
    descriptor: JSON.stringify(source.exactBox?.size ?? source.cylinder?.band ?? source.sphere?.band), original: source.exactGlb, bytes: source.exactGlb};
}

/** 🔒️ Requires loader custody, corroborated displays and unchanged operands around the proof. */
export async function proveStandaloneSeparation(stock: PlacedCutModel, cutters: readonly PlacedCutModel[], slices: Slices,
  prove: ProveExactSeparation | undefined, admitted: ((source: PlacedCutModel) => boolean) | undefined, progress?: (value: number) => void): Promise<boolean> {
  if (!prove || !admitted || stock.exactAssembly || !stock.exactGlb || !cutters.length) return false;
  const budget = cutterBudget(cutters), stockBytes = stock.exactGlb.byteLength;
  if (!budget || budget.count > MAX_EXACT_CUTTERS || stockBytes + budget.bytes > MAX_SOURCE_BYTES) return false;
  const prepared = await prepareCutters([...cutters, stock], slices, admitted, MAX_ASSEMBLY_DISPLAY_BYTES, MAX_SOURCE_BYTES);
  if (!prepared || prepared.operands.length !== budget.count + 1 || !sameBudget(cutters, budget)) return false;
  const original = prepared.operands.at(-1)!;
  if (original.format || original.source || original.bytes.byteLength !== stockBytes) return false;
  const tools = placedOperands(prepared.operands.slice(0, -1), original.matrix.clone().invert());
  try {
    const result = await prove({ stock: original.bytes, cutters: tools, tolerance: .001 }, {
      signal: slices.signal, onProgress: progress && (event => progress(exactCutFraction(event, budget.count))),
    });
    slices.signal?.throwIfAborted();
    if (result !== true) return false;
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return false;
  }
  return await prepared.current() && sameBudget(cutters, budget);
}

function relativePlacement(inverse: THREE.Matrix4, cutter: THREE.Matrix4): Float64Array {
  const values = inverse.clone().multiply(cutter).elements;
  return Float64Array.from([0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14], index => values[index]!);
}

type CutterReading = NonNullable<Awaited<ReturnType<typeof verify>>>;
type ProofOperand = { readonly bytes: Uint8Array; readonly matrix: THREE.Matrix4; readonly format?: "topology"; readonly source?: Uint8Array };

function cutterBudget(cutters: readonly PlacedCutModel[]): { count: number; bytes: number } | undefined {
  let count = 0, bytes = 0;
  for (const cutter of cutters) {
    if (cutter.exactAssembly) {
      if (!cutter.exactAssembly.length) return;
      count += cutter.exactAssembly.length;
      bytes += assemblySourceBytes(cutter.exactAssembly);
    } else {
      count++;
      bytes += cutter.exactGlb?.byteLength ?? Infinity;
    }
  }
  return {count, bytes};
}

function assemblySourceBytes(parts: NonNullable<PlacedCutModel["exactAssembly"]>): number {
  let bytes = 0;
  for (const { topologyBytes, sourceBytes } of parts) {
    if (!topologyBytes || (sourceBytes && sourceBytes.byteLength > MAX_EXACT_SOURCE_BYTES)) return Infinity;
    bytes += topologyBytes.byteLength + (sourceBytes?.byteLength ?? 0);
  }
  return bytes;
}

function sameBudget(cutters: readonly PlacedCutModel[], budget: { count: number; bytes: number }): boolean {
  const current = cutterBudget(cutters);
  return !!current && current.count === budget.count && current.bytes === budget.bytes;
}

function assemblyDisplayBytes(root: THREE.Object3D, parts: NonNullable<PlacedCutModel["exactAssembly"]>, limit: number): number | undefined {
  let bytes = 0;
  for (const part of parts) {
    if (!part.path.length || part.path.length > 256) return;
    let node = root;
    for (const index of part.path) {
      if (!Number.isSafeInteger(index) || index < 0 || !node.children[index]) return;
      node = node.children[index]!;
    }
    const geometry = (node as THREE.Mesh).geometry, position = geometry?.getAttribute("position"), index = geometry?.getIndex();
    if (!position || !(position.array.buffer instanceof ArrayBuffer) || index && !(index.array.buffer instanceof ArrayBuffer)) return;
    bytes += position.array.byteLength + (index?.array.byteLength ?? 0);
    if (bytes > limit) return;
  }
  return bytes;
}

async function prepareCutters(cutters: readonly PlacedCutModel[], slices: Slices, admitted: (source: PlacedCutModel) => boolean, displayBudget: number, sourceBudget: number) {
  const operands: ProofOperand[] = [];
  const standalone: { source: PlacedCutModel; reading: CutterReading; snapshot: { current(): boolean; bytes: number } }[] = [];
  const assemblies: { source: PlacedCutModel; root: THREE.Group; parts: NonNullable<PlacedCutModel["exactAssembly"]>; receipt: AssemblyCorroboration }[] = [];
  let meshBytes = 0;
  for (const source of cutters) {
    slices.signal?.throwIfAborted();
    if (!admitted(source)) return;
    const root = source.model, parts = source.exactAssembly;
    if (parts) {
      const sourceBytes = assemblySourceBytes(parts);
      if (sourceBytes > sourceBudget) return;
      const displayBytes = assemblyDisplayBytes(root, parts, displayBudget);
      if (displayBytes === undefined) return;
      const receipt = await slices.drain(corroborateAssembly(root, parts));
      if (!receipt || source.model !== root || source.exactAssembly !== parts || !admitted(source)) return;
      if (assemblyDisplayBytes(root, parts, displayBudget) !== displayBytes
        || assemblySourceBytes(parts) !== sourceBytes) return;
      displayBudget -= displayBytes;
      sourceBudget -= sourceBytes;
      assemblies.push({source, root, parts, receipt});
      for (const part of receipt.parts) operands.push({ bytes: part.topology, matrix: part.matrixWorld, format: "topology", source: part.source });
    } else {
      const reading = await verify(source, slices);
      if (!reading || reading.bytes.byteLength > sourceBudget) return;
      sourceBudget -= reading.bytes.byteLength;
      const snapshot = snapshotMesh(reading.geometry, Math.min(MAX_SOURCE_BYTES - meshBytes, displayBudget));
      if (!snapshot) return;
      displayBudget -= snapshot.bytes;
      meshBytes += snapshot.bytes;
      const captured = {...reading, bytes: reading.bytes.slice()};
      standalone.push({source, reading: captured, snapshot});
      operands.push({bytes: captured.bytes, matrix: captured.matrix});
    }
  }
  const current = async (): Promise<boolean> => {
    slices.signal?.throwIfAborted();
    for (const item of assemblies) {
      if (!admitted(item.source) || item.source.model !== item.root || item.source.exactAssembly !== item.parts || !await slices.drain(item.receipt.current())) return false;
    }
    for (const item of standalone) {
      if (!admitted(item.source)) return false;
      const reading = await verify(item.source, slices);
      if (!reading || !matchesSource(item.reading, reading)) return false;
    }
    for (const item of assemblies) {
      if (!admitted(item.source) || item.source.model !== item.root || item.source.exactAssembly !== item.parts || !await slices.drain(item.receipt.current())) return false;
    }
    for (const {source, reading, snapshot} of standalone) {
      reading.frame.updateWorldMatrix(true, false);
      if (!admitted(source) || source.model !== reading.model || source.exactAssembly || source.exactGlb !== reading.original
        || !reading.frame.matrixWorld.equals(reading.matrix) || source.exactGlb.length !== reading.bytes.length
        || !source.exactGlb.every((byte, i) => byte === reading.bytes[i]) || !snapshot.current()) return false;
    }
    slices.signal?.throwIfAborted();
    return true;
  };
  return {operands, current};
}

function placedOperands(operands: readonly ProofOperand[], inverse: THREE.Matrix4) {
  return operands.map(operand => ({bytes: operand.bytes, ...(operand.format ? {format: operand.format} : {}), ...(operand.source ? {source: operand.source} : {}), relativeTransform: relativePlacement(inverse, operand.matrix)}));
}

/** 🧩️ Reports whether every corroborated assembly part is separate from all cutters. */
export async function proveAssemblySeparation(stock: PlacedCutModel, cutters: readonly PlacedCutModel[], slices: Slices,
  prove: ProveExactSeparation, admitted: (source: PlacedCutModel) => boolean, progress?: (value: number) => void): Promise<boolean> {
  return !!await proveWholeAssemblyParts(stock, cutters, slices, prove, admitted, progress);
}

/** 🧩️ Preserves a whole assembly only when every drawable part is authenticated and remains separate. */
export async function proveWholeAssemblyParts(stock: PlacedCutModel, cutters: readonly PlacedCutModel[], slices: Slices,
  prove: ProveExactSeparation, admitted: (source: PlacedCutModel) => boolean, progress?: (value: number) => void): Promise<readonly SeparatedAssemblyPart[] | undefined> {
  const parts = stock.exactAssembly, root = stock.model;
  if (!parts?.length || !cutters.length || !admitted(stock) || cutters.some(cutter => !admitted(cutter))) return;
  const budget = cutterBudget(cutters);
  if (!budget || budget.count > MAX_EXACT_CUTTERS || parts.length * budget.count > MAX_EXACT_CUTTERS) return;
  const stockBytes = assemblySourceBytes(parts);
  const bytes = stockBytes + budget.bytes;
  if (bytes > MAX_SOURCE_BYTES) return;
  const displayBytes = assemblyDisplayBytes(root, parts, MAX_ASSEMBLY_DISPLAY_BYTES);
  if (displayBytes === undefined) return;
  const assembly = await slices.drain(corroborateAssembly(root, parts));
  if (!assembly || assemblyDisplayBytes(root, parts, MAX_ASSEMBLY_DISPLAY_BYTES) !== displayBytes) return;
  const tools = await prepareCutters(cutters, slices, admitted, MAX_ASSEMBLY_DISPLAY_BYTES - displayBytes, MAX_SOURCE_BYTES - stockBytes);
  if (!tools || tools.operands.length !== budget.count || !sameBudget(cutters, budget)
    || assemblySourceBytes(parts) !== stockBytes) return;
  try {
    for (const [index, part] of assembly.parts.entries()) {
      slices.signal?.throwIfAborted();
      const inverse = part.matrixWorld.invert();
      const stockSource = part.source;
      const result = await prove({ stock: part.topology, stockFormat: "topology", stockSource, tolerance: .001,
        cutters: placedOperands(tools.operands, inverse) },
      { signal: slices.signal, onProgress: progress && (event => progress((index + exactCutFraction(event, budget.count)) / parts.length)) });
      slices.signal?.throwIfAborted();
      if (result !== true) return;
    }
  } catch (error) {
    if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    return;
  }
  if (!await tools.current() || !await slices.drain(assembly.current()) || stock.model !== root || stock.exactAssembly !== parts || !admitted(stock)
    || !sameBudget(cutters, budget) || assemblySourceBytes(parts) !== stockBytes) return;
  slices.signal?.throwIfAborted();
  return assembly.parts.map((part, index) => {
    const { node, path } = parts[index]!;
    return { node, path: [...path], object: part.object, matrixWorld: part.matrixWorld, topology: part.topology };
  });
}

/** 🧾️ An independently retained assembly owner and its original topology and world frame. */
export interface SeparatedAssemblyPart {
  readonly node: number;
  readonly path: readonly number[];
  readonly object: THREE.Mesh;
  readonly matrixWorld: THREE.Matrix4;
  readonly topology: Uint8Array;
}

/** 🛡️ A bounded inventory whose original assembly and cutter custody can be rechecked after subtraction. */
export interface SeparatedAssemblyParts {
  readonly retained: readonly SeparatedAssemblyPart[];
  current(): Promise<boolean>;
}

/** 🧩️ Proves each independently retained owner separate from every cutter and every sibling. */
export async function proveSeparatedAssemblyParts(stock: PlacedCutModel, cutters: readonly PlacedCutModel[], slices: Slices,
  prove: ProveExactSeparation, admitted: (source: PlacedCutModel) => boolean, progress?: (value: number) => void): Promise<SeparatedAssemblyParts | undefined> {
  const parts = stock.exactAssembly, root = stock.model;
  if (!parts?.length || !cutters.length || !admitted(stock) || cutters.some(cutter => !admitted(cutter))) return;
  const budget = cutterBudget(cutters);
  if (!budget) return;
  const operands = budget.count + parts.length - 1;
  if (operands > MAX_EXACT_CUTTERS || parts.length * operands > MAX_EXACT_CUTTERS) return;
  const stockBytes = assemblySourceBytes(parts);
  const bytes = stockBytes + budget.bytes;
  if (bytes > MAX_SOURCE_BYTES) return;
  const displayBytes = assemblyDisplayBytes(root, parts, MAX_ASSEMBLY_DISPLAY_BYTES);
  if (displayBytes === undefined) return;
  const assembly = await slices.drain(corroborateAssembly(root, parts));
  if (!assembly || assemblyDisplayBytes(root, parts, MAX_ASSEMBLY_DISPLAY_BYTES) !== displayBytes) return;
  const owners = assembly.parts.map((part, index) => ({
    node: parts[index]!.node, path: Object.freeze([...parts[index]!.path]), object: part.object,
    matrix: part.matrixWorld, topology: part.topology, source: part.source,
  }));
  const tools = await prepareCutters(cutters, slices, admitted, MAX_ASSEMBLY_DISPLAY_BYTES - displayBytes, MAX_SOURCE_BYTES - stockBytes);
  if (!tools || tools.operands.length !== budget.count || !sameBudget(cutters, budget)
    || assemblySourceBytes(parts) !== stockBytes) return;
  const current = async (): Promise<boolean> => {
    slices.signal?.throwIfAborted();
    if (stock.model !== root || stock.exactAssembly !== parts || !admitted(stock) || !sameBudget(cutters, budget)
      || assemblySourceBytes(parts) !== stockBytes || !await slices.drain(assembly.current())) return false;
    if (!await tools.current()) return false;
    if (stock.model !== root || stock.exactAssembly !== parts || !admitted(stock) || !await slices.drain(assembly.current())) return false;
    slices.signal?.throwIfAborted();
    return true;
  };
  const retained: SeparatedAssemblyPart[] = [];
  for (const [index, owner] of owners.entries()) {
    slices.signal?.throwIfAborted();
    const inverse = owner.matrix.clone().invert();
    const siblings = owners.filter((_, other) => other !== index);
    let separated = false;
    try {
      separated = await prove({ stock: owner.topology, stockFormat: "topology", stockSource: owner.source, tolerance: .001,
        cutters: [...placedOperands(tools.operands, inverse),
          ...siblings.map(sibling => ({ bytes: sibling.topology, format: "topology" as const, source: sibling.source, relativeTransform: relativePlacement(inverse, sibling.matrix) }))] },
      { signal: slices.signal, onProgress: progress && (event => progress((index + exactCutFraction(event, operands)) / owners.length)) }) === true;
    } catch (error) {
      if (slices.signal?.aborted || error instanceof Error && (error.name === "AbortError" || error.message === "geometry.exact-solid-cancelled")) throw error;
    }
    slices.signal?.throwIfAborted();
    if (separated) retained.push(Object.freeze({ node: owner.node, path: owner.path, object: owner.object,
      get matrixWorld() { return owner.matrix.clone(); }, get topology() { return owner.topology.slice(); } }));
  }
  if (!await current()) return;
  return Object.freeze({ retained: Object.freeze(retained), current });
}


function matchesSource(previous: NonNullable<Awaited<ReturnType<typeof verify>>>, current: NonNullable<Awaited<ReturnType<typeof verify>>>): boolean {
  return current.model === previous.model && current.original === previous.original && current.frame === previous.frame && current.matrix.equals(previous.matrix) && current.mesh === previous.mesh
    && current.geometry === previous.geometry && current.material === previous.material && current.descriptor === previous.descriptor
    && current.bytes.length === previous.bytes.length && current.bytes.every((byte, i) => byte === previous.bytes[i]);
}
