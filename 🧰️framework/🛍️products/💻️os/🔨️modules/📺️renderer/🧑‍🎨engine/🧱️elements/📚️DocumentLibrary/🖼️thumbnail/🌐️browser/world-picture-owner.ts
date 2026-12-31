import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {World3dScene} from "@semio-tech/framework";
import {pictureContainsModelV1} from "./world-picture-difference.ts";
import {captureShownWorld3dV1,createShownWorld3dV1} from "../../../🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts";

/** 🧊️ Refuses empty or external models before asking a renderer to draw. */
export function drawableInlineWorldV1(value: Record<string,unknown>): World3dScene | null {
  if ([value.cameraJson,value.meshesJson,value.instancesJson,value.selectionJson].some(field => typeof field !== "string")) return null;
  try {
    const meshes: unknown = JSON.parse(value.meshesJson as string), instances: unknown = JSON.parse(value.instancesJson as string);
    if (!Array.isArray(meshes) || !Array.isArray(instances)) return null;
    const drawable = new Set<string>();
    const vector = (input: unknown, length: number) => Array.isArray(input) && input.length === length && input.every(number => typeof number === "number" && Number.isFinite(number));
    for (const mesh of meshes) {
      if (!mesh || typeof mesh !== "object" || typeof mesh.content === "string") return null;
      const data = mesh.data, positions = data?.positions, indices = data?.indices;
      if (typeof mesh.id !== "string" || !data || typeof data !== "object" || !Array.isArray(positions) || positions.length < 9 || positions.length % 3 || !positions.every((number: unknown) => typeof number === "number" && Number.isFinite(number)) || !Array.isArray(indices) || indices.length < 3 || indices.length % 3 || !indices.every((index: unknown) => Number.isInteger(index) && (index as number) >= 0 && (index as number) < positions.length / 3)) continue;
      if (data.mode !== undefined && data.mode !== "triangles") continue;
      if (data.colors?.length && (!Array.isArray(data.colors) || data.colors.length !== positions.length / 3 * 4)) continue;
      drawable.add(mesh.id);
    }
    if (!instances.some(instance => {
      if (!instance || typeof instance !== "object" || typeof instance.meshId !== "string" || !drawable.has(instance.meshId) || instance.matrix != null) return false;
      if (instance.position !== undefined && !vector(instance.position,3)) return false;
      if (instance.rotation !== undefined && (!vector(instance.rotation,4) || instance.rotation.every((number: number) => number === 0))) return false;
      if (instance.scale !== undefined && (!vector(instance.scale,3) || instance.scale.some((number: number) => number === 0))) return false;
      return true;
    })) return null;
    return value as unknown as World3dScene;
  } catch {return null;}
}

type Job = Readonly<{scene:World3dScene;documentId:string;windowId:string}>;
/** 🪞️ Owns one shell-mounted picture and its exact, temporary renderer registry. */
export function createWorldPictureOwnerV1(compare: typeof pictureContainsModelV1 = pictureContainsModelV1) {
  const registry = createShownWorld3dV1(), listeners = new Set<() => void>(), policy = schema.definitions.WorldPolicy.const;
  let serial = 0n;
  let environment: Readonly<{locale:string;terminology:string}> | null = null, host: object | null = null, job: Job | null = null, cancelActive: (() => void) | null = null;
  const publish = () => {for (const listener of [...listeners]) listener();};
  const clear = () => {if (job) {job = null; publish();}};
  return {
    registry,
    environment: () => environment,
    snapshot: () => job,
    subscribe: (listener: () => void) => {listeners.add(listener);return () => {listeners.delete(listener);};},
    mount: (locale: string, terminology: string) => {
      cancelActive?.(); const token = {}; host = token; environment = {locale,terminology}; publish();
      return () => {if (host === token) {host = null; environment = null; cancelActive?.(); clear(); publish();}};
    },
    capture: async (scene:World3dScene,windowId:string,signal:AbortSignal):Promise<Uint8Array|null> => {
      if (!host || !environment || !windowId || signal.aborted || job || !drawableInlineWorldV1(scene as unknown as Record<string,unknown>)) return null;
      const owner = host, documentId = `thumbnail:${++serial}`;
      const instances = JSON.parse(scene.instancesJson) as Array<Record<string,unknown>>;
      const ids = new Set(instances.flatMap(instance => typeof instance.id === "string" ? [typeof instance.interactionId === "string" ? instance.interactionId : instance.id] : []));
      if (!ids.size) return null;
      const fingerprint = (camera: {position?:unknown;target?:unknown;zoom?:unknown;projection?:unknown;fov?:unknown}) => JSON.stringify({position:camera.position,target:camera.target,zoom:camera.zoom,projection:camera.projection,fov:camera.fov});
      const receipt = (element: HTMLElement | null): boolean => {
        const canvas = element?.querySelector("canvas"), surface = canvas?.closest<HTMLElement>("[data-meshes-json]");
        if (!canvas || !surface || !surface.dataset.worldGeometryRevision || canvas.dataset.worldGeometryRevision !== surface.dataset.worldGeometryRevision) return false;
        try {const drawn: unknown = JSON.parse(canvas.dataset.worldGeometryDrawnIds ?? "null"); return Array.isArray(drawn) && drawn.some(id => typeof id === "string" && ids.has(id));} catch {return false;}
      };
      const pass = async (passScene: World3dScene, id: string, needsReceipt: boolean): Promise<{blob:Blob;camera:string;fingerprint:string} | null> => {
        if (signal.aborted || host !== owner) return null;
        const held: Job = {scene:passScene,windowId:id,documentId};job = held;publish();
        return new Promise<{blob:Blob;camera:string;fingerprint:string}|null>(resolve => {
          let done = false, busy = false, seen = -1;
          const finish = (value: {blob:Blob;camera:string;fingerprint:string}|null) => {if (done) return;done = true;clearTimeout(timer);clearInterval(poll);unsubscribe();signal.removeEventListener("abort",cancel);if (cancelActive === cancel) cancelActive = null;resolve(value);};
          const cancel = () => finish(null);cancelActive = cancel;
          const matching = () => registry.all().filter(row => row.documentId === documentId && row.windowId === id);
          const tick = () => {
            if (done || busy) return;
            if (signal.aborted || host !== owner || job !== held) return finish(null);
            const before = matching(), first = before[0];
            if (before.length !== 1 || !first?.drawn || needsReceipt && !receipt(first.element)) return;
            seen = registry.revision();const camera = JSON.stringify(first.camera), cameraKey = fingerprint(first.camera);busy = true;
            void captureShownWorld3dV1(registry,documentId,id,signal).then(blob => {
              if (done) return;
              const after = matching(), last = after[0];
              if (blob && !signal.aborted && host === owner && job === held && registry.revision() === seen && after.length === 1 && last?.drawn && last.scene === first.scene && last.element === first.element && last.capture === first.capture && last.surfaceId === first.surfaceId && last.controllerId === first.controllerId && fingerprint(last.camera) === cameraKey && (!needsReceipt || receipt(last.element))) return finish({blob,camera,fingerprint:cameraKey});
            }).catch(() => {}).finally(() => {busy = false;if (!done && registry.revision() !== seen) tick();});
          };
          const unsubscribe = registry.subscribe(tick), timer = setTimeout(cancel,policy.captureMilliseconds), poll = setInterval(tick,policy.pollMilliseconds);
          signal.addEventListener("abort",cancel,{once:true});tick();
        });
      };
      try {
        const actual = await pass(scene,windowId,true);if (!actual || signal.aborted || host !== owner) return null;
        const mask = {...scene,cameraJson:actual.camera,fitJson:JSON.stringify({enabled:false}),instancesJson:JSON.stringify(instances.map(instance => ({...instance,scale:[0,0,0]})))};
        const masked = await pass(mask,`${windowId}:mask:${serial}`,false);if (!masked || masked.fingerprint !== actual.fingerprint || signal.aborted || host !== owner) return null;
        if (!await compare(actual.blob,masked.blob,signal) || signal.aborted || host !== owner) return null;
        const bytes = new Uint8Array(await actual.blob.arrayBuffer());return signal.aborted || host !== owner ? null : bytes;
      } finally {cancelActive = null;clear();}
    },
  };
}
