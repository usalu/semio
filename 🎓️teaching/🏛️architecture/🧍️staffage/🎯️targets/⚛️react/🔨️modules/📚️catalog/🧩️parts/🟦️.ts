/** 🧩️ Revision-bound shared reads of independently transferred model volumes. */
import type { ScaleVolume } from "@teaching/staffage";
import { inflateZlib } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🎬️fbx/🗜️deflate/🟦️.ts";

/** 📦️ A compressed volume and the authored asset revision it belongs to. */
export type VolumePart = { readonly revision: string; readonly denominator: number; readonly codec: "deflate-base64"; readonly data: string };
/** 🎛️ A reader can withdraw independently and observe transfer progress. */
export type PartControl = { readonly signal?: AbortSignal; readonly progress?: (fraction: number) => void };
/** 📡️ The transport receives a shared cancellation signal and reports its progress. */
export type PartSource = (revision: string, denominator: number, control: Required<PartControl>) => Promise<VolumePart>;

type Run = { readonly controller: AbortController; readonly listeners: Set<(fraction: number) => void>; interested: number; settled: boolean; fraction: number; promise: Promise<VolumePart> };
const aborted = (signal?: AbortSignal): unknown => signal?.reason ?? new DOMException("Aborted", "AbortError");
const decoded = new WeakMap<VolumePart, ScaleVolume>();

/** 🔓️ Validates and decodes a part once; corrupt or mismatched content is never cached. */
export function volumeOfPart(part: VolumePart): ScaleVolume {
  const known = decoded.get(part);
  if (known !== undefined) return known;
  const bytes = Uint8Array.from(atob(part.data), (character) => character.charCodeAt(0));
  const value = JSON.parse(new TextDecoder().decode(inflateZlib(bytes))) as ScaleVolume;
  if (value === null || typeof value !== "object" || value.denominator !== part.denominator || (value.status !== "authored" && value.status !== "unavailable") || (value.status === "authored" && (!Array.isArray(value.body) || !Array.isArray(value.thermal) || !Array.isArray(value.structure)))) throw new Error("Invalid model volume part");
  decoded.set(part, value);
  return value;
}


/** 🗃️ Deduplicates part transfers while keeping caller cancellation and retry independent. */
export class VolumePartCache {
  readonly #source: PartSource;
  readonly #runs = new Map<string, Run>();
  readonly #capacity: number;

  constructor(source: PartSource, capacity = 64) {
    if (!Number.isInteger(capacity) || capacity < 1) throw new RangeError("Capacity must be positive");
    this.#source = source;
    this.#capacity = capacity;
  }

  /** 🗑️ Forgets a part that failed semantic checks against its index. */
  forget(revision: string, denominator: number): void { this.#runs.delete(`${revision}/${denominator}`); }

  /** 📥️ Reads one exact part; a failed, stale or abandoned read can be retried. */
  read(revision: string, denominator: number, control: PartControl = {}): Promise<VolumePart> {
    if (control.signal?.aborted) return Promise.reject(aborted(control.signal));
    if (!/^sha256:[0-9a-f]{64}$/u.test(revision) || ![50, 100, 200, 500].includes(denominator)) return Promise.reject(new RangeError("Invalid asset revision or scale"));
    const key = `${revision}/${denominator}`;
    let run = this.#runs.get(key);
    if (run === undefined || run.controller.signal.aborted) {
      const controller = new AbortController();
      run = { controller, listeners: new Set(), interested: 0, settled: false, fraction: 0, promise: Promise.resolve(null as never) };
      const current = run;
      this.#runs.set(key, current);
      current.promise = Promise.resolve().then(() => { controller.signal.throwIfAborted(); return this.#source(revision, denominator, { signal: controller.signal, progress: (fraction) => {
        if (controller.signal.aborted || !Number.isFinite(fraction)) return;
        current.fraction = Math.max(current.fraction, Math.min(1, Math.max(0, fraction)));
        for (const listener of current.listeners) listener(current.fraction);
      } }); }).then((part) => {
        controller.signal.throwIfAborted();
        if (part.revision !== revision || part.denominator !== denominator || part.codec !== "deflate-base64" || typeof part.data !== "string" || part.data === "") throw new Error("Volume part does not match the requested asset revision and scale");
        volumeOfPart(part);
        current.settled = true;
        current.fraction = 1;
        for (const listener of current.listeners) listener(1);
        for (const [candidate, item] of this.#runs) {
          if (this.#runs.size <= this.#capacity) break;
          if (item.settled && item !== current) this.#runs.delete(candidate);
        }
        return part;
      }, (error) => { throw error; }).catch((error: unknown) => {
        if (this.#runs.get(key) === current) this.#runs.delete(key);
        throw error;
      });
    } else {
      this.#runs.delete(key);
      this.#runs.set(key, run);
    }
    const current = run;
    current.interested++;
    return new Promise((resolve, reject) => {
      let finished = false;
      const progress = (fraction: number): void => control.progress?.(fraction);
      const finish = (error?: unknown, part?: VolumePart): void => {
        if (finished) return;
        finished = true;
        control.signal?.removeEventListener("abort", cancel);
        current.listeners.delete(progress);
        current.interested--;
        if (current.interested === 0 && !current.settled) {
          current.controller.abort();
          if (this.#runs.get(key) === current) this.#runs.delete(key);
        }
        if (error !== undefined) reject(error); else resolve(part!);
      };
      const cancel = (): void => finish(aborted(control.signal));
      current.listeners.add(progress);
      progress(current.fraction);
      control.signal?.addEventListener("abort", cancel, { once: true });
      void current.promise.then((part) => finish(undefined, part), (error) => finish(error));
      if (control.signal?.aborted) cancel();
    });
  }
}
