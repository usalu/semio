/** 🧊️ Model files a command takes as GLB: before the host stores a picked or dropped mesh file, it is converted or checked in
 * slices on the same progress and cancellation as the read. A command asks for this with a hidden argument.
 * @see ../🗂️byte-file-import/🟦️.ts */
import type { AppDefinition } from "@semio-tech/framework";
import { ModelFault, modelGlbStepsV1, modelGltfFileSetStepsV1, type Steps } from "./🔄️conversion/🟦️.ts";

export const MODEL_FILE_GLB_ARG = "fileModelAsGlb";
/** 🧺️ A command that accepts one normalized GLB made from a selected glTF file set. */
export const MODEL_FILE_SET_GLB_ARG = "fileModelSetAsGlb";
/** 🚫️ What a command receives instead of the content of a model file that is not stored. */
export const MODEL_FILE_REFUSED_SCHEME = "semio-refused:";
const GLB_MEDIA_TYPE = "model/gltf-binary";
const SLICE_MILLISECONDS = 16;
const MAXIMUM_GLTF_SET_BYTES = 8 * 1024 * 1024;

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string }>[] }>;
type Control = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number) => void }>;
/** 📦️ A selected file as the import reads it: the file to read in its place, or why nothing is read. The command is told the
 * picked `name` either way. */
export type ModelFileV1 = Readonly<{ name: string; file: File } | { name: string; refusal: string }>;

/** 🔎️ Whether `action` takes its model files as GLB. */
export function modelFileAsGlbV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  const command = [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].find((entry) => entry.id === action);
  return command?.args?.some((arg) => arg.id === MODEL_FILE_GLB_ARG) === true;
}

/** 🔎️ Whether `action` accepts one GLB normalized from a glTF file set. */
export function modelFileSetAsGlbV1(app: AppDefinition | undefined, action: string): boolean {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  const command = [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].find((entry) => entry.id === action);
  return command?.args?.some((arg) => arg.id === MODEL_FILE_SET_GLB_ARG) === true;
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

/** 🧰️ Normalizes one reserved original into GLB, keeping its selection name under the original-media loan. */
export async function normalizedOriginalModelV1(file: File, maximumBytes: number, control: Control): Promise<File> {
  if (file.size === 0) throw new ModelFault("empty");
  if (file.size > maximumBytes) throw new ModelFault("too-large");
  control.signal.throwIfAborted();
  const bytes = new Uint8Array(await file.arrayBuffer());
  control.signal.throwIfAborted();
  const glb = await sliced(modelGlbStepsV1(file.name, file.type, bytes, maximumBytes), control);
  control.signal.throwIfAborted();
  return new File([glb === bytes ? file : glb], file.name, { type: GLB_MEDIA_TYPE });
}

/** 🧊️ The GLB `file` stands for. A file above `above` is kept beside the document as it is, so it has to be a checked GLB here;
 * a smaller one is only replaced when its GLB is kept beside the document, and else left for the command to read. */
async function modelFileV1(file: File, above: number, maximumBytes: number, control: Control): Promise<ModelFileV1> {
  const name = file.name, kept = { name, file };
  if (file.size > maximumBytes) return kept;
  const bytes = new Uint8Array(await file.arrayBuffer());
  control.signal.throwIfAborted();
  try {
    const glb = await sliced(modelGlbStepsV1(name, file.type, bytes, maximumBytes), control);
    if (file.size <= above && glb.length <= above) return kept;
    return { name, file: glb === bytes ? file : new File([glb], `${name.replace(/\.[^.]*$/, "")}.glb`, { type: GLB_MEDIA_TYPE }) };
  } catch (error) {
    if (!(error instanceof ModelFault)) throw error;
    return file.size <= above ? kept : { name, refusal: MODEL_FILE_REFUSED_SCHEME + error.statement };
  }
}

/** 🗂️ {@link modelFileV1} of every selected file, one after the other. */
export async function modelFilesV1(files: readonly File[], above: number, maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  const models: ModelFileV1[] = [];
  for (const [index, file] of files.entries()) {
    models.push(await modelFileV1(file, above, maximumBytes, { signal: control.signal, progress: (completed, total) => control.progress(index * total + completed, files.length * total) }));
  }
  return models;
}

/** 🧺️ Resolves an explicitly selected companion set at its primary model's position among standalone models. */
export async function modelSelectionV1(files: readonly File[], above: number, maximumBytes: number, control: Control): Promise<readonly ModelFileV1[]> {
  const companions = new Set(files.filter((file) => /\.(?:bin|png|jpe?g)$/iu.test(file.name)));
  if (companions.size === 0) return modelFilesV1(files, above, maximumBytes, control);
  control.signal.throwIfAborted();
  const models = files.filter((file) => !companions.has(file));
  const primaries = models.filter((file) => /\.gltf$/iu.test(file.name));
  if (primaries.length !== 1) return [{ name: primaries[0]?.name ?? files[0]!.name, refusal: MODEL_FILE_REFUSED_SCHEME + "malformed" }];
  const output: ModelFileV1[] = [];
  for (const [index, file] of models.entries()) {
    control.signal.throwIfAborted();
    const progress: Control = { signal: control.signal, progress: (completed, total) => control.progress(index * total + completed, models.length * total) };
    if (file === primaries[0]) output.push(...await modelFileSetV1([file, ...companions], maximumBytes, progress));
    else output.push(await modelFileV1(file, above, maximumBytes, progress));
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
    if (files.length > 64 || files.reduce((total, file) => total + file.size + file.name.length, 0) > maximumBytes) throw new ModelFault("too-large");
    const resources: { name: string; bytes: Uint8Array }[] = [];
    for (const [index, file] of files.entries()) {
      control.signal.throwIfAborted();
      resources.push({ name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) });
      control.signal.throwIfAborted();
      control.progress(index + 1, files.length * 2);
    }
    const glb = await sliced(modelGltfFileSetStepsV1(resources, maximumBytes), { signal: control.signal, progress: (completed, total) => control.progress(files.length * total + completed * files.length, files.length * total * 2) });
    control.signal.throwIfAborted();
    return [{ name, file: new File([glb], `${name.replace(/\.gltf$/iu, "")}.glb`, { type: GLB_MEDIA_TYPE }) }];
  } catch (error) {
    if (!(error instanceof ModelFault)) throw error;
    return [{ name, refusal: MODEL_FILE_REFUSED_SCHEME + error.statement }];
  }
}
