/** 🧊️ Model files a command takes as GLB: before the host stores a picked or dropped mesh file, it is converted or checked in
 * slices on the same progress and cancellation as the read. A command asks for this with a hidden argument.
 * @see ../🗂️byte-file-import/🟦️.ts */
import type { AppDefinition } from "@semio-tech/framework";
import { ModelFault, modelFormatV1, modelGlbRangeStepsV1, modelGlbStepsV1, modelGltfFileSetStepsV1, modelPreparedObjSetStepsV1, type ObjSourceV1, type Steps } from "./🔄️conversion/🟦️.ts";
import { resolveObjMaterialsV1 } from "./🔄️conversion/🖌️obj-materials.ts";
import { MAXIMUM_OBJ_SET_BYTES } from "./🔄️conversion/📎️obj-source.ts";
import { statedPictureSizeV1 } from "../📐️picture-limit/📄️header/🟦️.ts";
import { MAX_IMAGE_PIXELS, MAX_IMAGE_SIDE } from "../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { awaitAbortableFileWorkV1, readBlobBytesBoundedV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/📖️bounded-blob.ts";
import { writeGlbBlob } from "../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { GLB_BREP_SOURCE_EXTENSION, MAX_BREP_SOURCE_BYTES, MAX_BREP_SOURCE_PREFIX_BYTES, brepAttachmentIndex, brepRawBufferView, isBrepSourceCarrier } from "../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";
import { BREP_ASSEMBLY_EXTENSION } from "../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.ts";

export const MODEL_FILE_GLB_ARG = "fileModelAsGlb";
/** 🧺️ A command that accepts one normalized GLB made from a selected glTF file set. */
export const MODEL_FILE_SET_GLB_ARG = "fileModelSetAsGlb";
export const OBJ_FILE_SET_GLB_ARG = "fileObjSetAsGlb";
/** 🚫️ What a command receives instead of the content of a model file that is not stored. */
export const MODEL_FILE_REFUSED_SCHEME = "semio-refused:";
const GLB_MEDIA_TYPE = "model/gltf-binary";
const SLICE_MILLISECONDS = 16;
export const MAXIMUM_GLTF_SET_BYTES = 8 * 1024 * 1024;
export { MAXIMUM_OBJ_SET_BYTES };
const MAXIMUM_MODEL_SELECTION_FILES = 64;
const GLTF_COMPANION_EXTENSIONS = [".bin", ".png", ".jpg", ".jpeg"];
const OBJ_COMPANION_EXTENSIONS = [".mtl", ".png", ".jpg", ".jpeg"];

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; presentation?: Readonly<{ kind?: string }> }>[] }>;
type Control = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number) => void; preview?: (file: File) => void }>;
/** 📦️ A selected file as the import reads it: the file to read in its place, or why nothing is read. The command is told the
 * picked `name` either way. */
export type ModelFileV1 = Readonly<{ name: string; file: File } | { name: string; refusal: string }>;

/** 🔎️ Whether `action` takes its model files as GLB. */
export function modelFileAsGlbV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  const command = [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].find((entry) => entry.id === action);
  return command?.args?.some((arg) => arg.id === MODEL_FILE_GLB_ARG) === true;
}

/** 🔎️ Whether the mixed file chooser validates GLB and glTF without replacing their bytes. */
export function validatesPickedModelsV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  return [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].find((entry) => entry.id === action)?.args?.some((arg) => arg.id === "fileValidateGlb") === true;
}

/** 🧊️ Validates picked Puzzle model bytes while leaving other files and accepted originals intact. */
export async function validatePickedModelsV1(files: readonly File[], maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  const results: ModelFileV1[] = [];
  for (const [index, file] of files.entries()) {
    control.signal.throwIfAborted();
    const prefix = await readBlobBytesBoundedV1(file.slice(0, 4), { signal: control.signal, maximumBytes: 4, chunkBytes: 4, progress: () => {} });
    const glb = prefix.length === 4 && prefix[0] === 103 && prefix[1] === 108 && prefix[2] === 84 && prefix[3] === 70;
    if ((!glb && !/\.(glb|gltf)$/i.test(file.name)) || file.size > maximumBytes) { results.push({ name: file.name, file }); continue; }
    const model = glb ? new File([file], "model.glb", { type: GLB_MEDIA_TYPE }) : file;
    await normalizedOriginalModelV1(model, maximumBytes, { signal: control.signal, progress: (done, total) => control.progress(index * total + done, files.length * total), preview: control.preview });
    results.push({ name: file.name, file });
  }
  return results;
}

/** 🔎️ Whether `action` accepts one GLB normalized from a glTF file set. */
export function modelFileSetAsGlbV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  const command = [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].find((entry) => entry.id === action);
  return command?.args?.some((arg) => arg.id === MODEL_FILE_SET_GLB_ARG) === true;
}

/** 🧺️ Widens only a bounded, declared browser model chooser to explicitly selected glTF or OBJ companions. */
export function modelFileSetPickerV1(app: AppDefinition | undefined, action: string, request: Readonly<{ accept: string; readAs?: string; multiple: boolean; maxFileBytes?: number; referenceAbove?: number }>): Readonly<{ accept: string; multiple: boolean }> {
  const unchanged = { accept: request.accept, multiple: request.multiple };
  if (request.readAs !== "dataUrl" || !Number.isSafeInteger(request.maxFileBytes) || request.maxFileBytes! < 1 || !Number.isFinite(request.referenceAbove) || request.referenceAbove! < 0) return unchanged;
  const tokens = request.accept.split(",").map(value => value.trim().toLowerCase());
  const gltf = tokens.includes(".gltf") && declaresModelFileSetV1(app, action);
  const obj = tokens.includes(".obj") && declaresObjFileSetV1(app, action);
  if (!gltf && !obj) return unchanged;
  const extensions = new Set([...(gltf ? GLTF_COMPANION_EXTENSIONS : []), ...(obj ? OBJ_COMPANION_EXTENSIONS : [])]);
  const extra = [...extensions].filter(extension => !tokens.includes(extension));
  return { accept: [request.accept, ...extra].join(","), multiple: true };
}

/** 🪪️ Checks that the command uniquely declares the hidden glTF file-set capability. */
export function declaresModelFileSetV1(app: AppDefinition | undefined, action: string): boolean {
  return declaresModelFileSetMarkerV1(app, action, MODEL_FILE_SET_GLB_ARG);
}

/** 🖌️ Checks for the separate, explicitly declared OBJ companion lane. */
export function declaresObjFileSetV1(app: AppDefinition | undefined, action: string): boolean {
  return declaresModelFileSetMarkerV1(app, action, OBJ_FILE_SET_GLB_ARG);
}

function declaresModelFileSetMarkerV1(app: AppDefinition | undefined, action: string, marker: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  const matches = [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].filter(command => command.id === action);
  const markers = matches.length === 1 ? matches[0]!.args?.filter(arg => arg.id === marker) ?? [] : [];
  return markers.length === 1 && markers[0]!.presentation?.kind === "hidden";
}

/** 🧩️ Whether the selected name has a supported glTF companion extension. */
export function isModelFileSetCompanionV1(file: Pick<File, "name">): boolean {
  const name = file.name.toLowerCase();
  return GLTF_COMPANION_EXTENSIONS.some(extension => name.endsWith(extension));
}

/** 🖼️ Recognizes material and image companions in an explicit OBJ selection. */
export function isObjFileSetCompanionV1(file: Pick<File, "name">): boolean {
  const name = file.name.toLowerCase();
  return OBJ_COMPANION_EXTENSIONS.some(extension => name.endsWith(extension));
}

async function sliced<Result>(steps: Steps<Result>, control: Control): Promise<Result> {
  let since = performance.now();
  for (let step = steps.next(); ; step = steps.next()) {
    if (step.done) return step.value;
    if (performance.now() - since < SLICE_MILLISECONDS) continue;
    control.progress(Math.round(step.value * 100), 100);
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    control.signal.throwIfAborted();
    since = performance.now();
  }
}

function readModelRange(file: Blob, offset: number, length: number, signal: AbortSignal, progress: Control["progress"] = () => {}) {
  signal.throwIfAborted();
  if (length === 0) return Promise.resolve(new Uint8Array(0));
  if (offset > file.size - length) throw new ModelFault("malformed");
  return readBlobBytesBoundedV1(file, { signal, maximumBytes: length, chunkBytes: 256 * 1024, progress }, { offset, length });
}

async function verifiedGlbBlob(file: Blob, maximumBytes: number, control: Control) {
  const steps = modelGlbRangeStepsV1(file.size, maximumBytes);
  let progress = 0, since = performance.now();
  const report = (completed: number) => {
    if (completed > progress) {
      progress = completed;
      control.progress(completed, file.size);
    }
    control.signal.throwIfAborted();
  };
  let step = steps.next();
  while (step.done !== true) {
    const next = step.value;
    if (typeof next === "number") {
      report(Math.floor(next * file.size));
      if (performance.now() - since >= SLICE_MILLISECONDS) {
        await new Promise<void>(resolve => setTimeout(resolve, 0));
        control.signal.throwIfAborted();
        since = performance.now();
      }
      step = steps.next();
    } else {
      const readingMetadata = next.offset === 0 || next.offset === 20;
      const bytes = await readModelRange(file, next.offset, next.length, control.signal, done => {
        if (readingMetadata) report(Math.min(Math.floor(file.size / 2), next.offset + done));
      });
      control.signal.throwIfAborted();
      step = steps.next(bytes);
    }
  }
  return step.value;
}

/** 🧰️ Checks the preview's structural ranges and embedded resources without copying its geometry. */
export async function verifyModelGlbPreviewV1(file: File, signal: AbortSignal): Promise<void> {
  await verifiedGlbBlob(file, file.size, { signal, progress() {} });
}

/** 📖️ Reads just the structural ranges of a GLB before handing its immutable File to custody. */
async function checkedGlbFile(file: File, maximumBytes: number, control: Control) {
  const declared = modelFormatV1(file.name, file.type, new Uint8Array(0));
  if (declared !== "glb") {
    if (declared !== undefined && file.type !== GLB_MEDIA_TYPE) return undefined;
    const prefix = await readModelRange(file, 0, Math.min(file.size, 4), control.signal);
    if (modelFormatV1(file.name, file.type, prefix) !== "glb") return undefined;
  }
  const verified = await verifiedGlbBlob(file, maximumBytes, control);
  control.progress(1, 1);
  control.signal.throwIfAborted();
  return verified;
}

function previewWithoutAnalyticSource(file: File, { document, binaryOffset }: Awaited<ReturnType<typeof verifiedGlbBlob>>): File {
  const { buffers, bufferViews, extensions, extensionsUsed, extensionsRequired, ...renderable } = document;
  if (!Array.isArray(buffers) || buffers.length !== 1 || buffers[0]?.uri !== undefined ||
      !Array.isArray(bufferViews) || bufferViews.length < 2 ||
      !extensions || typeof extensions !== "object" || Object.keys(extensions).length !== 1 ||
      !Array.isArray(extensionsUsed) || extensionsUsed.some(extension => extension !== GLB_BREP_SOURCE_EXTENSION) ||
      (extensionsRequired !== undefined && (!Array.isArray(extensionsRequired) ||
        extensionsRequired.some(extension => extension !== GLB_BREP_SOURCE_EXTENSION)))) return file;
  const sourceIndex = brepAttachmentIndex((extensions as Record<string, unknown>)[GLB_BREP_SOURCE_EXTENSION]);
  if (sourceIndex !== bufferViews.length - 1) return file;
  const source = brepRawBufferView(bufferViews[sourceIndex], MAX_BREP_SOURCE_BYTES);
  if (!source || source.buffer !== 0) return file;
  if (Array.isArray(document.accessors) && document.accessors.some(accessor => accessor?.bufferView === sourceIndex ||
      accessor?.sparse?.indices?.bufferView === sourceIndex || accessor?.sparse?.values?.bufferView === sourceIndex)) return file;
  if (Array.isArray(document.images) && document.images.some(image => image?.bufferView === sourceIndex)) return file;
  const views = bufferViews.slice(0, -1);
  let length = 0;
  for (const view of views) {
    if (!view || typeof view !== "object") return file;
    const { byteStride: _stride, ...range } = view;
    const span = brepRawBufferView(range, source.byteOffset);
    if (!span || span.buffer !== 0 || span.byteOffset + span.byteLength > source.byteOffset) return file;
    length = Math.max(length, span.byteOffset + span.byteLength);
  }
  const compact = { ...renderable, buffers: [{ ...buffers[0], byteLength: length }], bufferViews: views };
  const geometry = file.slice(binaryOffset, binaryOffset + length);
  const preview = writeGlbBlob(compact, [geometry]);
  return preview.size < file.size ? new File([preview], file.name, { type: GLB_MEDIA_TYPE }) : file;
}

/** 📎️ Embeds a BRep source in the GLB preview derived by the same issued file job. */
export async function composeOriginalBrepGlbV1(preview: Blob, source: Blob, maximumBytes: number, control: Control): Promise<Blob> {
  control.signal.throwIfAborted();
  if (source.size > MAX_BREP_SOURCE_BYTES || preview.size > maximumBytes) throw new ModelFault("too-large");
  const prefix = await readModelRange(source, 0, Math.min(source.size, MAX_BREP_SOURCE_PREFIX_BYTES), control.signal);
  let matches: boolean;
  try { matches = isBrepSourceCarrier(prefix, source.size); }
  catch { throw new ModelFault("malformed"); }
  if (!matches) throw new ModelFault("malformed");
  const total = preview.size + source.size;
  const { document, binary, binaryOffset } = await verifiedGlbBlob(preview, maximumBytes, {
    signal: control.signal, progress: completed => control.progress(completed, total),
  });
  const buffers = document.buffers;
  const declaredExtensions = document.extensions;
  if (declaredExtensions !== undefined && (!declaredExtensions || typeof declaredExtensions !== "object" || Array.isArray(declaredExtensions))) throw new ModelFault("malformed");
  const extensions = declaredExtensions as Record<string, unknown> | undefined;
  if (!Array.isArray(buffers) || buffers.length !== 1 || typeof buffers[0]?.byteLength !== "number" ||
      buffers[0].uri !== undefined || binary === 0 || binary % 4 !== 0 || binaryOffset % 4 !== 0 ||
      binary - buffers[0].byteLength > 3 || binaryOffset + binary !== preview.size ||
      extensions?.[GLB_BREP_SOURCE_EXTENSION] !== undefined || extensions?.[BREP_ASSEMBLY_EXTENSION] !== undefined) throw new ModelFault("malformed");
  const views = document.bufferViews;
  const used = document.extensionsUsed;
  if ((views !== undefined && !Array.isArray(views)) ||
      (used !== undefined && (!Array.isArray(used) || used.some(entry => typeof entry !== "string")))) throw new ModelFault("malformed");
  const originalViews = views ?? [];
  const sourceOffset = Math.ceil(binary / 4) * 4;
  const updated = {
    ...document,
    buffers: [{ ...buffers[0], byteLength: sourceOffset + source.size }],
    bufferViews: [...originalViews, { buffer: 0, byteOffset: sourceOffset, byteLength: source.size }],
    extensions: { ...extensions, [GLB_BREP_SOURCE_EXTENSION]: { bufferView: originalViews.length } },
    extensionsUsed: [...new Set([...(used ?? []), GLB_BREP_SOURCE_EXTENSION])],
  };
  control.signal.throwIfAborted();
  let output: Blob;
  try {
    output = writeGlbBlob(updated, [preview.slice(binaryOffset, binaryOffset + binary), new Uint8Array(sourceOffset - binary), source], maximumBytes);
  } catch (error) {
    if (error instanceof RangeError) throw new ModelFault("too-large");
    throw error;
  }
  control.progress(total, total);
  control.signal.throwIfAborted();
  return output;
}

/** 🧰️ Normalizes one reserved original into GLB, keeping its selection name under the original-media loan. */
export async function normalizedOriginalModelV1(file: File, maximumBytes: number, control: Control): Promise<File> {
  if (file.size === 0) throw new ModelFault("empty");
  if (file.size > maximumBytes) throw new ModelFault("too-large");
  control.signal.throwIfAborted();
  const verified = await checkedGlbFile(file, maximumBytes, control);
  if (verified) {
    control.preview?.(previewWithoutAnalyticSource(file, verified));
    return new File([file], file.name, { type: GLB_MEDIA_TYPE });
  }
  const bytes = await readBlobBytesBoundedV1(file, { signal: control.signal, maximumBytes, chunkBytes: 256 * 1024, progress: (completed, total) => control.progress(completed, total * 2) });
  control.signal.throwIfAborted();
  const glb = await sliced(modelGlbStepsV1(file.name, file.type, bytes, maximumBytes), { signal: control.signal, progress: (completed, total) => control.progress(total + completed, total * 2) });
  control.signal.throwIfAborted();
  control.progress(1, 1);
  const normalized = new File([glb === bytes ? file : glb], file.name, { type: GLB_MEDIA_TYPE });
  control.preview?.(normalized);
  return normalized;
}

/** 🧊️ The GLB `file` stands for. A file above `above` is kept beside the document as it is, so it has to be a checked GLB here;
 * a smaller one is only replaced when its GLB is kept beside the document, and else left for the command to read. */
async function modelFileV1(file: File, above: number, maximumBytes: number, control: Control): Promise<ModelFileV1> {
  const name = file.name, kept = { name, file };
  control.signal.throwIfAborted();
  if (file.size > maximumBytes) {
    control.progress(1, 1);
    return kept;
  }
  let checkingGlb = true;
  try {
    const verified = await checkedGlbFile(file, maximumBytes, control);
    checkingGlb = false;
    if (verified) {
      control.preview?.(previewWithoutAnalyticSource(file, verified));
      return kept;
    }
    const bytes = await readBlobBytesBoundedV1(file, {
      signal: control.signal,
      maximumBytes,
      chunkBytes: 256 * 1024,
      progress: (completed, total) => control.progress(completed, total * 2),
    });
    control.signal.throwIfAborted();
    const glb = await sliced(modelGlbStepsV1(name, file.type, bytes, maximumBytes), {
      signal: control.signal,
      progress: (completed, total) => control.progress(total + completed, total * 2),
    });
    control.signal.throwIfAborted();
    control.progress(1, 1);
    const keepOriginal = file.size <= above && glb.length <= above;
    if (keepOriginal && !control.preview) return kept;
    const normalized = glb === bytes ? file : new File([glb], `${name.replace(/\.[^.]*$/, "")}.glb`, { type: GLB_MEDIA_TYPE });
    control.preview?.(normalized);
    return keepOriginal ? kept : { name, file: normalized };
  } catch (error) {
    if (!(error instanceof ModelFault)) throw error;
    control.signal.throwIfAborted();
    control.progress(1, 1);
    if (!checkingGlb && file.size <= above && error.fault !== "external" && error.fault !== "too-large") return kept;
    return { name, refusal: MODEL_FILE_REFUSED_SCHEME + error.statement };
  }
}

/** 🗂️ {@link modelFileV1} of every selected file, one after the other. */
export async function modelFilesV1(files: readonly File[], above: number, maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  const models: ModelFileV1[] = [];
  for (const [index, file] of files.entries()) {
    models.push(await modelFileV1(file, above, maximumBytes, { signal: control.signal, progress: (completed, total) => control.progress(index * total + completed, files.length * total), preview: control.preview }));
  }
  return models;
}

/** 🧺️ Resolves an explicitly selected companion set at its primary model's position among standalone models. */
export async function modelSelectionV1(files: readonly File[], above: number, maximumBytes: number, control: Control, formats: Readonly<{ gltf: boolean; obj: boolean }> = { gltf: true, obj: false }): Promise<readonly ModelFileV1[]> {
  const first = files[0];
  if (!first) return [];
  control.signal.throwIfAborted();
  const oversized = [{ name: first.name, refusal: MODEL_FILE_REFUSED_SCHEME + "too-large" }];
  if (files.length > MAXIMUM_MODEL_SELECTION_FILES || (files.length > 1 && files.reduce((total, file) => total + file.size, 0) > maximumBytes)) return oversized;

  const objFiles = files.filter(file => /\.obj$/iu.test(file.name));
  const gltfFiles = files.filter(file => /\.gltf$/iu.test(file.name));
  const objCompanions = files.filter(isObjFileSetCompanionV1);
  const hasMtl = files.some(file => /\.mtl$/iu.test(file.name));
  if (formats.obj && objFiles.length > 0 && gltfFiles.length > 0 && objCompanions.length > 0) {
    return [{ name: objFiles[0]!.name, refusal: MODEL_FILE_REFUSED_SCHEME + "malformed" }];
  }
  const objSet = formats.obj && (hasMtl || (objFiles.length > 0 && gltfFiles.length === 0 && objCompanions.length > 0));
  if (objSet && (objFiles.length !== 1 || files.some(file => !/\.(?:obj|mtl|png|jpe?g|glb|stl|ply)$/iu.test(file.name)))) {
    return [{ name: objFiles[0]?.name ?? first.name, refusal: MODEL_FILE_REFUSED_SCHEME + "malformed" }];
  }
  if (!objSet && !formats.gltf) return modelFilesV1(files, above, maximumBytes, control);
  const companions = new Set(objSet ? objCompanions : files.filter(isModelFileSetCompanionV1));
  const models = files.filter(file => !companions.has(file));
  const primaries = objSet ? objFiles : companions.size === 0 ? [] : models.filter(file => /\.gltf$/iu.test(file.name));
  if (companions.size > 0 && primaries.length !== 1) return [{ name: primaries[0]?.name ?? first.name, refusal: MODEL_FILE_REFUSED_SCHEME + "malformed" }];
  const output: ModelFileV1[] = [];
  let normalizedBytes = 0;
  for (const [index, file] of models.entries()) {
    control.signal.throwIfAborted();
    const progress: Control = { signal: control.signal, progress: (completed, total) => control.progress(index * total + completed, models.length * total), preview: control.preview };
    const result = file === primaries[0]
      ? (await (objSet ? modelObjFileSetV1([file, ...companions], maximumBytes, progress) : modelFileSetV1([file, ...companions], maximumBytes, progress)))[0]!
      : await modelFileV1(file, above, maximumBytes, progress);
    if ("file" in result) normalizedBytes += result.file.size;
    if (files.length > 1 && normalizedBytes > maximumBytes) return oversized;
    output.push(result);
    control.progress(index + 1, models.length);
  }
  return output;
}

/** 📦️ Resolves one selected glTF set into a single GLB before any file is handed to the command. */
export async function modelFileSetV1(files: readonly File[], maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  maximumBytes = Math.min(maximumBytes, MAXIMUM_GLTF_SET_BYTES);
  const primary = files.filter((file) => file.name.toLowerCase().endsWith(".gltf"));
  const name = primary[0]?.name ?? files[0]?.name ?? "model.gltf";
  try {
    if (primary.length !== 1) throw new ModelFault("malformed");
    if (files.length > MAXIMUM_MODEL_SELECTION_FILES) throw new ModelFault("too-large");
    const selection = files.map(file => ({ file, path: file.webkitRelativePath || file.name }));
    const inputBytes = files.reduce((total, file) => total + file.size, 0);
    const utf8 = new TextEncoder();
    if (inputBytes + selection.reduce((total, { path }) => total + utf8.encode(path).byteLength, 0) > maximumBytes) throw new ModelFault("too-large");
    const resources: { name: string; bytes: Uint8Array }[] = [];
    const totalBytes = Math.max(1, inputBytes);
    let readBytes = 0;
    for (const { file, path } of selection) {
      control.signal.throwIfAborted();
      const bytes = await readBlobBytesBoundedV1(file, { signal: control.signal, maximumBytes, chunkBytes: 256 * 1024, progress: (completed) => control.progress(readBytes + completed, totalBytes * 2) });
      resources.push({ name: path, bytes });
      readBytes += file.size;
    }
    const glb = await sliced(modelGltfFileSetStepsV1(resources, maximumBytes), { signal: control.signal, progress: (completed, total) => control.progress(total + completed, total * 2) });
    control.signal.throwIfAborted();
    control.progress(1, 1);
    const file = new File([glb], `${name.replace(/\.gltf$/iu, "")}.glb`, { type: GLB_MEDIA_TYPE });
    control.preview?.(file);
    return [{ name, file }];
  } catch (error) {
    if (!(error instanceof ModelFault)) throw error;
    return [{ name, refusal: MODEL_FILE_REFUSED_SCHEME + error.statement }];
  }
}


async function verifyObjImageDecodeV1(bytes: Uint8Array<ArrayBuffer>, mediaType: string, path: string, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  if (typeof globalThis.createImageBitmap !== "function" && typeof globalThis.Image !== "function") return;
  const image = new Blob([bytes], { type: mediaType });
  try {
    if (typeof globalThis.createImageBitmap === "function") {
      await awaitAbortableFileWorkV1(signal, () => createImageBitmap(image).then(bitmap => bitmap.close()));
    } else {
      const element = new Image();
      const url = URL.createObjectURL(image);
      try {
        element.src = url;
        await awaitAbortableFileWorkV1(signal, () => element.decode());
      } finally {
        URL.revokeObjectURL(url);
      }
    }
  } catch {
    signal.throwIfAborted();
    throw new ModelFault("malformed", path);
  }
}

/** 📦️ Resolves only selected OBJ companions, retaining every original in the derived GLB. */
export async function modelObjFileSetV1(files: readonly File[], maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  const primary = files.find(file => /\.obj$/iu.test(file.name));
  const name = primary?.name ?? files[0]?.name ?? "model.obj";
  const extent = Math.min(maximumBytes, MAXIMUM_OBJ_SET_BYTES);
  const encoder = new TextEncoder();
  const total = files.reduce((sum, file) => sum + file.size + encoder.encode(file.webkitRelativePath || file.name).byteLength, 0);
  try {
    if (!primary || files.some(file => !/\.obj$/iu.test(file.name) && !isObjFileSetCompanionV1(file))) throw new ModelFault("malformed");
    if (files.length > MAXIMUM_MODEL_SELECTION_FILES || total > extent) throw new ModelFault("too-large");
    const inputs: { name: string; bytes: Uint8Array<ArrayBuffer> }[] = [];
    let reported = -1;
    const phase = (index: number, completed: number, work: number) => {
      const next = index + completed / Math.max(1, work);
      if (next <= reported) return;
      reported = next;
      control.progress(next, 4);
    };
    let read = 0;
    for (const file of files) {
      control.signal.throwIfAborted();
      const bytes = await readBlobBytesBoundedV1(file, { signal: control.signal, maximumBytes: extent, chunkBytes: 256 * 1024,
        progress: completed => phase(0, read + completed, total) });
      inputs.push({ name: file.webkitRelativePath || file.name, bytes });
      read += file.size;
    }
    phase(1, 0, 1);
    const model = await sliced(resolveObjMaterialsV1(inputs, extent), { signal: control.signal, progress: (done, work) => phase(1, done, work) });
    const sources: ObjSourceV1[] = [];
    let pixels = 0;
    for (const { name: path, bytes } of inputs) {
      control.signal.throwIfAborted();
      if (bytes.length === 0) throw new ModelFault("malformed", path);
      const digest = await awaitAbortableFileWorkV1(control.signal, () => crypto.subtle.digest("SHA-256", bytes));
      const sha256 = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
      const raw = { path, sha256, bytes };
      if (/\.obj$/iu.test(path)) sources.push({ ...raw, role: "obj" });
      else if (/\.mtl$/iu.test(path)) sources.push({ ...raw, role: "mtl" });
      else {
        const mediaType = /\.png$/iu.test(path) ? "image/png" : "image/jpeg";
        const dimensions = statedPictureSizeV1(bytes);
        if (!dimensions) throw new ModelFault("malformed", path);
        if (dimensions.width > MAX_IMAGE_SIDE || dimensions.height > MAX_IMAGE_SIDE ||
            (pixels += dimensions.width * dimensions.height) > MAX_IMAGE_PIXELS) throw new ModelFault("too-large");
        await verifyObjImageDecodeV1(bytes, mediaType, path, control.signal);
        sources.push({ ...raw, role: "texture", mediaType });
      }
      phase(2, sources.length, inputs.length);
    }
    const glb = await sliced(modelPreparedObjSetStepsV1(model, extent, sources), { signal: control.signal, progress: (done, work) => phase(3, done, work) });
    control.signal.throwIfAborted();
    phase(4, 0, 1);
    const file = new File([glb], `${name.replace(/\.obj$/iu, "")}.glb`, { type: GLB_MEDIA_TYPE });
    control.preview?.(file);
    return [{ name, file }];
  } catch (error) {
    if (!(error instanceof ModelFault)) throw error;
    return [{ name, refusal: MODEL_FILE_REFUSED_SCHEME + error.statement }];
  }
}
