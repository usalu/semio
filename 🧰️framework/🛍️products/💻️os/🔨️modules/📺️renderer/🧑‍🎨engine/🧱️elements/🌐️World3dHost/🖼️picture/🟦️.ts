import { PENDING_WORLD_MESH } from "../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";
/** 🖼️ A PNG of the current view at a chosen size, optionally without background, drawn on the surface's own context and
 * saved as a download. A surface asks for one with `environmentJson.pictureRequest`; each new `id` saves once.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}; pinned by `🧪️tests/🖼️picture`.
 */
import { Vector2 } from "@semio-tech/ui-react";

export const WORLD_PICTURE_LIMIT = 8192;

export type WorldPictureRequest = { readonly id: string; readonly width: number | null; readonly height: number | null; readonly transparent: boolean; readonly filename: string };

const side = (value: unknown): number | null => (typeof value === "number" && Number.isFinite(value) && value >= 1 ? Math.round(value) : null);

/** 📨️ The request an environment carries, `null` without a usable `id`. */
export function parseWorldPictureRequest(environment: unknown): WorldPictureRequest | null {
  const source = (environment as { readonly pictureRequest?: Record<string, unknown> } | null | undefined)?.pictureRequest;
  const id = typeof source?.id === "number" ? String(source.id) : source?.id;
  if (!source || typeof id !== "string" || id === "") return null;
  const name = typeof source.filename === "string" ? source.filename.replace(/[\\/:*?"<>|]+/g, "-").replace(/\.png$/i, "").trim() : "";
  return { id, width: side(source.width), height: side(source.height), transparent: source.transparent === true, filename: `${name || "view"}.png` };
}

/** 📐️ The pixels to draw: a missing side follows the view's aspect, and neither exceeds the limit. */
export function worldPictureSize(request: Pick<WorldPictureRequest, "width" | "height">, viewWidth: number, viewHeight: number, limit: number = WORLD_PICTURE_LIMIT): readonly [number, number] {
  const aspect = viewWidth > 0 && viewHeight > 0 ? viewWidth / viewHeight : 1;
  const width = request.width ?? (request.height === null ? Math.max(viewWidth, 1) : request.height * aspect);
  const height = request.height ?? width / aspect;
  const share = Math.min(1, limit / Math.max(width, height));
  return [Math.max(1, Math.round(width * share)), Math.max(1, Math.round(height * share))];
}

type Camera = { aspect?: number; manual?: boolean; left?: number; right?: number; top?: number; bottom?: number; isOrthographicCamera?: boolean; isPerspectiveCamera?: boolean; updateProjectionMatrix: () => void };
type Scene = { background: unknown; traverse: (visit: (object: { visible: boolean; userData: Record<string, unknown>; parent: unknown }) => void) => void };

export type WorldPictureView = {
  readonly gl: {
    readonly domElement: { readonly toBlob: (done: (blob: Blob | null) => void, mime: string) => void };
    readonly capabilities: { readonly maxTextureSize: number };
    readonly getPixelRatio: () => number;
    readonly setPixelRatio: (ratio: number) => void;
    readonly getSize: (out: never) => { readonly x: number; readonly y: number };
    readonly setSize: (width: number, height: number, updateStyle: boolean) => void;
    readonly getClearAlpha: () => number;
    readonly setClearAlpha: (alpha: number) => void;
    readonly render: (scene: never, camera: never) => void;
  };
  readonly scene: Scene;
  readonly camera: Camera;
  readonly invalidate: () => void;
};

/** 🧻️ A copy of the drawn frame over an opaque colour, for a surface whose page shows through. */
export type WorldPictureFlatten = (frame: WorldPictureView["gl"]["domElement"], width: number, height: number) => Pick<WorldPictureView["gl"]["domElement"], "toBlob">;

/** 🎨️ The first background painted behind `element`, in any CSS notation; white when none paints. */
export function worldPageColor(element: Element | null, style: (element: Element) => string = (at) => getComputedStyle(at).backgroundColor): string {
  for (let at = element; at; at = at.parentElement) {
    const color = style(at);
    if (color && color !== "transparent" && !/^rgba\(.*,\s*0\)$/.test(color)) return color;
  }
  return "#ffffff";
}

const overPage: WorldPictureFlatten = (frame, width, height) => {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d")!;
  context.fillStyle = worldPageColor(frame as unknown as Element);
  context.fillRect(0, 0, width, height);
  context.drawImage(frame as unknown as CanvasImageSource, 0, 0);
  return canvas;
};

/** 📸️ Draws one frame at the requested size, takes it and puts the surface back before the browser shows anything. */
export function renderWorldPicture(view: WorldPictureView, request: WorldPictureRequest, flatten: WorldPictureFlatten = overPage): Promise<Blob> {
  const { gl, scene, camera } = view;
  const ratio = gl.getPixelRatio();
  const size = gl.getSize(new Vector2() as never);
  const [viewWidth, viewHeight] = [size.x, size.y];
  const [width, height] = worldPictureSize(request, viewWidth * ratio, viewHeight * ratio, Math.min(WORLD_PICTURE_LIMIT, gl.capabilities.maxTextureSize));
  const background = scene.background;
  const alpha = gl.getClearAlpha();
  const frustum = { aspect: camera.aspect, left: camera.left, right: camera.right };
  const omitted: { visible: boolean }[] = [];
  scene.traverse((object) => {
    if (object.visible && (typeof object.userData.gumballHandleKind === "string" || object.userData[PENDING_WORLD_MESH] === true)) omitted.push(object);
  });
  return new Promise<Blob>((resolve, reject) => {
    const take = (blob: Blob | null) => (blob ? resolve(blob) : reject(new Error("the picture could not be encoded")));
    try {
      for (const object of omitted) object.visible = false;
      if (request.transparent) {
        scene.background = null;
        gl.setClearAlpha(0);
      }
      gl.setPixelRatio(1);
      gl.setSize(width, height, false);
      if (camera.isOrthographicCamera && camera.top !== undefined && camera.bottom !== undefined) {
        const half = ((camera.top - camera.bottom) / 2) * (width / height);
        const centre = ((camera.left ?? 0) + (camera.right ?? 0)) / 2;
        camera.left = centre - half;
        camera.right = centre + half;
      } else camera.aspect = width / height;
      camera.updateProjectionMatrix();
      gl.render(scene as never, camera as never);
      const picture = !request.transparent && !background ? flatten(gl.domElement, width, height) : gl.domElement;
      picture.toBlob(take, "image/png");
    } catch (error) {
      reject(error instanceof Error ? error : new Error(String(error)));
    } finally {
      for (const object of omitted) object.visible = true;
      scene.background = background;
      gl.setClearAlpha(alpha);
      gl.setPixelRatio(ratio);
      gl.setSize(viewWidth, viewHeight, false);
      Object.assign(camera, frustum.aspect === undefined ? { left: frustum.left, right: frustum.right } : { aspect: frustum.aspect });
      camera.updateProjectionMatrix();
      gl.render(scene as never, camera as never);
      view.invalidate();
    }
  });
}

/** 🚦 The picture export status and its dismissal or cancellation action. */
export type WorldPictureStatus = { readonly error: boolean; readonly cancel: () => void };

/** ⏳ Starts a scheduled picture delivery and suppresses a late result after cancellation. */
export function startWorldPictureDelivery(ports: {
  readonly schedule: (run: () => void) => () => void;
  readonly render: () => Promise<Blob>;
  readonly save: (picture: Blob, isCurrent: () => boolean) => void | Promise<void>;
  readonly onStatus: (status: WorldPictureStatus | null) => void;
}): () => void {
  let live = true;
  let rendering = false;
  let unschedule = () => {};
  const release = () => {
    if (!live) return;
    live = false;
    unschedule();
  };
  const cancel = () => {
    if (!live) return;
    release();
    ports.onStatus(null);
  };
  ports.onStatus({ error: false, cancel });
  if (live) unschedule = ports.schedule(() => {
    if (!live || rendering) return;
    rendering = true;
    void (async () => {
      try {
        const picture = await ports.render();
        if (!live) return;
        await ports.save(picture, () => live);
        if (live) cancel();
      } catch {
        if (live) ports.onStatus({ error: true, cancel });
      }
    })();
  });
  return release;
}
