import { expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./image-custody.json";

test("the active scene retains one decode per source and abandons superseded images", async () => {
  const started: string[] = [];
  const cancelled: string[] = [];
  const active = new Map<string, { resolve: () => void; reject: () => void }>();
  const OriginalImage = globalThis.Image;
  class ControlledImage {
    src = "";
    decoding = "";
    decode(): Promise<void> {
      started.push(this.src);
      return new Promise((resolve, reject) => {
        active.set(this.src, { resolve, reject: () => reject(new Error("invalid image")) });
      });
    }
    removeAttribute(name: string): void {
      if (name === "src") cancelled.push(this.src);
    }
  }
  globalThis.Image = ControlledImage as unknown as typeof Image;
  try {
    let json = "[]";
    const session = new JsonLayersCanvasSession(() => json, { x: 0, y: 0, zoom: 1 }, () => {});
    const preload = Reflect.get(session, "preloadImages").bind(session) as () => Promise<void>;
    const cache = Reflect.get(session, "imageCache") as ReadonlyMap<string, HTMLImageElement>;
    for (const step of fixture.steps) {
      json = JSON.stringify(step.sources.map((src) => ({ image: { src } })));
      void preload();
      for (const action of step.actions) {
        const decoder = active.get(action.source);
        expect(decoder).toBeDefined();
        if (action.outcome === "success") decoder?.resolve();
        else decoder?.reject();
      }
      await new Promise<void>((resolve) => setTimeout(resolve, 0));
      expect(started).toEqual(step.started);
      expect(cancelled).toEqual(step.cancelled);
      expect([...cache.keys()]).toEqual(step.paintable);
    }
  } finally {
    globalThis.Image = OriginalImage;
  }
});
