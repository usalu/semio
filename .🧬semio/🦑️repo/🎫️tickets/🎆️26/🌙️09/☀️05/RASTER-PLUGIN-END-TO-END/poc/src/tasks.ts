/** ⏳️ Cancellable long operations in workers with a progress dialog. */
import { runOperation, type Task } from "./filters.ts";
import type { Name } from "./worker.ts";
import type { Layer } from "./doc.ts";
import type { Buffer } from "./ops.ts";
import { t, type Key } from "./i18n.ts";
import { h, status } from "./state.ts";

export let busy = false;
export type Run = <T>(name: Name, args: unknown[]) => Promise<T>;
export const PROGRESS = "progress";

export async function task<T>(label: Key, work: (run: Run, progress: (done: number) => void, watch: <V>(task: Task<V>) => Promise<V>) => Promise<T>): Promise<T | null> {
  if (busy) return null;
  busy = true;
  const started = performance.now();
  const bar = h("progress", { max: 1, value: 0, "aria-label": t(label) });
  let current: Task<unknown> | null = null, cancelled = false;
  const cancel = () => ((cancelled = true), current?.cancel());
  const box = h("dialog", { "aria-label": t(label), class: "task", oncancel: (event: Event) => (event.preventDefault(), cancel()) }, h("h2", {}, t(label)), bar, h("p", { class: "row" }, h("button", { type: "button", id: "task-cancel", onclick: cancel }, t("cancel"))));
  const timer = setTimeout(() => (document.body.append(box), box.showModal()), 150);
  const progress = (done: number) => (bar.value = done);
  const watch = async <V>(next: Task<V>): Promise<V> => {
    if (cancelled) {
      next.result.catch(() => {});
      next.cancel();
      throw new DOMException("cancelled", "AbortError");
    }
    current = next;
    const value = await next.result;
    if (cancelled) throw new DOMException("cancelled", "AbortError");
    return value;
  };
  const run: Run = <V>(name: Name, args: unknown[]) => watch(runOperation<V>(name, args, progress));
  try {
    const value = await work(run, progress, watch);
    status(`${t(label)} · ${Math.round(performance.now() - started)} ms`);
    return value;
  } catch (error) {
    status((error as Error).name === "AbortError" ? `${t(label)} · ${t("cancelled")}` : String(error));
    return null;
  } finally {
    clearTimeout(timer);
    box.remove();
    busy = false;
  }
}

export type Placed = { layer: Layer; buffer: Buffer; canvas: HTMLCanvasElement };
export const stage = async (layer: Layer, buffer: Buffer): Promise<Placed> => ({ layer, buffer, canvas: await layer.prepare(buffer.data, buffer.width, buffer.height, buffer.mask) });
export function place({ layer, buffer, canvas }: Placed): void {
  layer.x = buffer.x;
  layer.y = buffer.y;
  layer.replace(buffer.data, buffer.width, buffer.height, buffer.mask, canvas);
}
