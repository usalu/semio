/** 📎️ The file answer of an input of kind `file`: one picked file, bounded, sent through the input's own `change` binding in
 * the framework's chunked import envelope, which the plugin host reassembles before the app action sees it.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; a leaf with no renderer imports.
 */
import { IMPORT_CHUNK_BYTES, importChunkArguments } from "@semio-tech/framework";
import { UI_INPUT_FILE_MAX_BYTES } from "@semio-tech/ui-contract/component";
import { readBlobBytesBoundedV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

/** 🍕️ Raw bytes one chunk carries: their base64 text is exactly one import chunk. */
export const FILE_ANSWER_QUANTUM_BYTES = (IMPORT_CHUNK_BYTES / 4) * 3;

/** 🚧️ The bound a field enforces: its own `maxBytes`, never above the framework's. */
export function fileAnswerMaximumBytesV1(maxBytes: number | null | undefined): number {
  return Math.min(maxBytes ?? UI_INPUT_FILE_MAX_BYTES, UI_INPUT_FILE_MAX_BYTES);
}

const MEDIA_TYPE = /^[a-z0-9][a-z0-9!#$&^_.+-]{0,126}\/[a-z0-9][a-z0-9!#$&^_.+-]{0,126}$/i;

/** 🏷️ A file answer's `type/subtype`; a file the platform cannot type is unspecified bytes. */
export function fileAnswerMediaTypeV1(type: string): string {
  const essence = type.split(";", 1)[0]!.trim();
  return MEDIA_TYPE.test(essence) ? essence.toLowerCase() : "application/octet-stream";
}

export type FileAnswerArgumentsV1 = Readonly<Record<string, string | number>>;

/** 🎒️ The arguments of chunk `chunk` of `chunkCount`; `payload` is that chunk's base64 text. */
export function fileAnswerArgumentsV1(file: Readonly<{ name: string; mediaType: string; size: number }>, payload: string, chunk: number, chunkCount: number): FileAnswerArgumentsV1 {
  return { ...importChunkArguments(file.name, { payload, chunk, chunkCount }), mediaType: file.mediaType, size: file.size };
}

/** 🧹️ The answer that removes a file: the same envelope with an empty name. */
export const FILE_ANSWER_CLEAR_V1: FileAnswerArgumentsV1 = fileAnswerArgumentsV1({ name: "", mediaType: "", size: 0 }, "", 0, 1);

export type FileAnswerOutcomeV1 = "added" | "tooLarge" | "cancelled" | "failed";

/** 📤️ Reads and sends one file a chunk at a time, so no more than one chunk is held, progress is visible after each and a
 * cancel stops before the next; the plugin receives nothing until the last chunk. A file above `maximumBytes` is refused
 * before any byte is read. */
export async function sendFileAnswerV1(
  file: Blob & { readonly name: string },
  control: Readonly<{ maximumBytes: number; signal: AbortSignal; send(args: FileAnswerArgumentsV1): Promise<boolean>; progress(completed: number, total: number): void }>
): Promise<FileAnswerOutcomeV1> {
  if (file.size > control.maximumBytes) return "tooLarge";
  const head = { name: file.name, mediaType: fileAnswerMediaTypeV1(file.type), size: file.size };
  const chunkCount = Math.max(1, Math.ceil(file.size / FILE_ANSWER_QUANTUM_BYTES));
  try {
    for (let chunk = 0; chunk < chunkCount; chunk += 1) {
      control.progress(chunk * FILE_ANSWER_QUANTUM_BYTES, file.size);
      const slice = file.slice(chunk * FILE_ANSWER_QUANTUM_BYTES, (chunk + 1) * FILE_ANSWER_QUANTUM_BYTES);
      const bytes = await readBlobBytesBoundedV1(slice, { signal: control.signal, maximumBytes: FILE_ANSWER_QUANTUM_BYTES, chunkBytes: FILE_ANSWER_QUANTUM_BYTES, progress: () => undefined });
      if (control.signal.aborted) return "cancelled";
      if (!(await control.send(fileAnswerArgumentsV1(head, btoa(String.fromCharCode(...bytes)), chunk, chunkCount)))) return "failed";
      if (control.signal.aborted && chunk + 1 < chunkCount) return "cancelled";
    }
  } catch {
    return control.signal.aborted ? "cancelled" : "failed";
  }
  control.progress(file.size, file.size);
  return "added";
}
