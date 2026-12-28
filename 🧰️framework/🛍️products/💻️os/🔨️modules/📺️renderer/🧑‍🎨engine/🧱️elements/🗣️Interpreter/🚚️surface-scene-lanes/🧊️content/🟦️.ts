/** 🧊️ Content-addressed scene resources of one mounted surface: the references a scene lane names, the frames the guest answers with, what is held and what to ask for next.
 *
 * 🧱️ Child module of {@link ../../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { parseWindowResourcePage, WINDOW_RESOURCE, WindowResourceReader, windowResourceOwner, type WindowResource } from "@semio-tech/ui-contract/window-resource";
import { type UiNodeId, type UiNodeRecord } from "@semio-tech/framework";
import { packedTextLeaf } from "../../../🔌️PluginRuntime/🧳️packed-text/🟦️.ts";
import { type UiDocumentState } from "../../../📃️UiDocumentStore/🟦️.tsx";

/** 🛤️ The scene lane whose entries name content. */
export const SCENE_CONTENT_LANE_KEY = "framework.scene.world3d.meshes";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** 🔑️ The `content` references of a lane's entries, each once, in lane order. */
export function sceneContentReferences(laneText: string | undefined): readonly string[] {
  if (!laneText?.includes("\"content\"")) return [];
  try {
    const entries = JSON.parse(laneText) as readonly { readonly content?: unknown }[];
    return [...new Set(entries.flatMap((entry) => (typeof entry?.content === "string" ? [entry.content] : [])))];
  } catch {
    return [];
  }
}

/** ✂️ The content keys of one reference: one `<digest>.<bytes>` per resource, joined by `+` when the content exceeds one resource. */
export function sceneContentKeys(reference: string): readonly string[] {
  return reference.split("+");
}

/** 📄️ The complete text of the surface's content carrier, `undefined` while a node of it is still missing. */
export function sceneContentText(state: UiDocumentState, record: UiNodeRecord): string | undefined {
  const root = record.children?.map((id) => state.nodes.get(id)).find((child) => child?.key === WINDOW_RESOURCE.contentBodyKey);
  if (!root) return undefined;
  const stack: UiNodeId[] = [...(root.children ?? [])].reverse();
  let text = "";
  while (stack.length > 0) {
    const node = state.nodes.get(stack.pop()!);
    if (!node) return undefined;
    if (node.component.type === "text") text += packedTextLeaf(node.component.value, node.component.dataAttributes);
    for (let index = (node.children ?? []).length - 1; index >= 0; index -= 1) stack.push(node.children![index]!);
  }
  return text;
}

export type SceneContentFrame = Readonly<{ key: string; text: string | undefined }>;

/** 🖼️ Splits a content carrier text into its frames, `<page key> <utf8 bytes>\n<payload>` or `<resource key> gone\n`; an incomplete tail is left out. */
export function sceneContentFrames(carrier: string): readonly SceneContentFrame[] {
  const bytes = encoder.encode(carrier);
  const frames: SceneContentFrame[] = [];
  let at = 0;
  while (at < bytes.length) {
    const end = bytes.indexOf(10, at);
    if (end < 0) break;
    const [key, size] = decoder.decode(bytes.subarray(at, end)).split(" ");
    at = end + 1;
    if (!key || !size) break;
    if (size === "gone") {
      frames.push({ key, text: undefined });
      continue;
    }
    const length = Number(size);
    if (!Number.isSafeInteger(length) || length <= 0 || at + length > bytes.length) break;
    frames.push({ key, text: decoder.decode(bytes.subarray(at, at + length)) });
    at += length;
  }
  return frames;
}

export type SceneContentRequest = Readonly<{ key: string; page: number }>;

/** 🗃️ The content one mounted surface holds. Verified text lives only until every part of its reference arrived and was parsed. */
export class SceneContentStore {
  private readonly owner: string;
  private readonly parsed = new Map<string, unknown>();
  private readonly texts = new Map<string, string>();
  private readonly readers = new Map<string, WindowResourceReader>();
  private readonly gone = new Set<string>();
  private references: readonly string[] = [];
  private scene: unknown;
  private carrier = "";

  constructor(window: string, surfaceKey: string) {
    this.owner = windowResourceOwner(window, `${surfaceKey}/${WINDOW_RESOURCE.contentBodyKey}`);
  }

  get contents(): ReadonlyMap<string, unknown> {
    return this.parsed;
  }

  /** ⏳️ Keep an outstanding subscription while the guest waits for the named resource. */
  awaiting(key: string): boolean {
    const prefix = `${WINDOW_RESOURCE.prefix}${this.owner}.`;
    const name = key.slice(prefix.length);
    return key.startsWith(prefix) && this.gone.has(name) && !this.texts.has(name);
  }

  private resource(key: string): WindowResource | undefined {
    return parseWindowResourcePage(`${WINDOW_RESOURCE.prefix}${this.owner}.${key}.1`)?.resource;
  }

  /** 🔭️ Takes the references of the newest scene; a changed set or `scene` forgets every `gone` answer. */
  want(references: readonly string[], scene?: unknown): void {
    if (scene !== this.scene || references.length !== this.references.length || references.some((reference, index) => reference !== this.references[index])) this.gone.clear();
    this.references = references;
    this.scene = scene;
  }

  /** 📥️ Accepts the frames of one publication's carrier text; a page only through its resource reader, a repeated or foreign frame is ignored, and so is a resource `known` names. */
  accept(carrier: string, known?: ReadonlySet<string>): void {
    for (const frame of carrier === this.carrier ? [] : sceneContentFrames(carrier)) {
      if (!frame.key.startsWith(`${WINDOW_RESOURCE.prefix}${this.owner}.`)) continue;
      if (frame.text === undefined) {
        this.gone.add(frame.key.slice(`${WINDOW_RESOURCE.prefix}${this.owner}.`.length));
        continue;
      }
      const page = parseWindowResourcePage(frame.key);
      if (!page) continue;
      const key = page.resource.key.slice(`${WINDOW_RESOURCE.prefix}${this.owner}.`.length);
      if (this.texts.has(key) || known?.has(key)) continue;
      const reader = this.readers.get(key) ?? new WindowResourceReader(page.resource);
      if (page.index !== reader.next) continue;
      if (!reader.accept(page, frame.text)) {
        console.error("Scene content page failed its content check", frame.key);
        this.gone.add(key);
        continue;
      }
      const text = reader.next === undefined ? reader.take() : undefined;
      if (text === undefined) this.readers.set(key, reader);
      else {
        this.readers.delete(key);
        this.texts.set(key, text);
      }
    }
    for (const reference of this.references) {
      if (this.parsed.has(reference)) continue;
      const parts = sceneContentKeys(reference).map((key) => this.texts.get(key));
      if (parts.some((part) => part === undefined)) continue;
      try {
        this.parsed.set(reference, JSON.parse(parts.join("")));
      } catch {
        console.error("Scene content is not JSON", reference);
      }
    }
    this.carrier = carrier;
    for (const reference of this.references) if (this.parsed.has(reference)) for (const key of sceneContentKeys(reference)) this.texts.delete(key);
  }

  holds(references: readonly string[]): boolean {
    return references.every((reference) => this.parsed.has(reference));
  }

  /** 🚚️ Whether any page of `reference` has arrived. */
  started(reference: string): boolean {
    return sceneContentKeys(reference).some((key) => this.readers.has(key) || this.texts.has(key));
  }

  /** 🕳️ Whether `reference` still has a resource to fetch that the guest has not answered `gone`. */
  pending(reference: string): boolean {
    return !this.parsed.has(reference) && sceneContentKeys(reference).some((key) => !this.texts.has(key) && !this.gone.has(key));
  }

  /** 📨️ The next batch for the newest scene, in lane order, bounded by the contract's batch limits; the guest serves as much of it as one publication fits. A reference with something left to fetch is taken only while `admit` accepts it. */
  batch(admit?: (reference: string) => boolean): readonly SceneContentRequest[] {
    const requests: SceneContentRequest[] = [];
    let bytes = 0;
    for (const reference of this.references) {
      if (this.parsed.has(reference) || admit && (requests.length >= WINDOW_RESOURCE.contentBatchResources || bytes >= WINDOW_RESOURCE.contentBatchBytes || !this.pending(reference) || !admit(reference))) continue;
      for (const key of sceneContentKeys(reference)) {
        const resource = this.resource(key);
        if (!resource || this.texts.has(key) || this.gone.has(key) || requests.some((request) => request.key === resource.key)) continue;
        if (requests.length >= WINDOW_RESOURCE.contentBatchResources || bytes >= WINDOW_RESOURCE.contentBatchBytes) return requests;
        const reader = this.readers.get(key);
        requests.push({ key: resource.key, page: reader?.next ?? 1 });
        bytes += resource.bytes - (reader?.completedBytes ?? 0);
      }
    }
    return requests;
  }

  /** 📊️ Bytes held and named by the newest scene; `held` names the references another owner already has. */
  progress(held?: (reference: string) => boolean): Readonly<{ received: number; total: number }> {
    let received = 0;
    let total = 0;
    for (const reference of this.references) {
      for (const key of sceneContentKeys(reference)) {
        const bytes = this.resource(key)?.bytes ?? 0;
        total += bytes;
        received += this.parsed.has(reference) || this.texts.has(key) || held?.(reference) ? bytes : this.readers.get(key)?.completedBytes ?? 0;
      }
    }
    return { received, total };
  }

  /** 🧹️ Drops every content that neither the shown nor the newest scene names. */
  retain(shown: readonly string[]): void {
    const kept = new Set([...shown, ...this.references]);
    const keys = new Set([...kept].flatMap(sceneContentKeys));
    for (const reference of this.parsed.keys()) if (!kept.has(reference)) this.parsed.delete(reference);
    for (const held of [this.texts, this.readers]) for (const key of held.keys()) if (!keys.has(key)) held.delete(key);
  }
}
