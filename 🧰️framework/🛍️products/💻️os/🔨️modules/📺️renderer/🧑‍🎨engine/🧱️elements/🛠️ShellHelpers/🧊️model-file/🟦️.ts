/** 🧊️ Model files a command takes as GLB: before the host stores a picked or dropped mesh file, it is converted or checked in
 * slices on the same progress and cancellation as the read. A command asks for this with a hidden argument.
 * @see ../🗂️byte-file-import/🟦️.ts */
import type { AppDefinition } from "@semio-tech/framework";
import { ModelFault, modelGlbStepsV1, type Steps } from "./🔄️conversion/🟦️.ts";

export const MODEL_FILE_GLB_ARG = "fileModelAsGlb";
/** 🚫️ What a command receives instead of the content of a model file that is not stored. */
export const MODEL_FILE_REFUSED_SCHEME = "semio-refused:";
const GLB_MEDIA_TYPE = "model/gltf-binary";
const SLICE_MILLISECONDS = 16;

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
