from pathlib import Path
import os
changes={}
def get(p):
 p=Path(p);return changes[p] if p in changes else p.read_text()
def put(p,s):changes[Path(p)]=s
def replace(p,a,b):
 s=get(p);assert s.count(a)==1,(str(p),a[:70],s.count(a));put(p,s.replace(a,b))
r=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost')
contract=r/'📷️capture-contract/🟦️.ts'
old='''    presented(scope: string, camera: object, sample: T | null): void { frame = sample === null ? null : { scope, camera, sample }; },'''
new='''    presented(scope: string, camera: object, sample: T | null): void {
      if (sample === null) { frame = null; return; }
      if (frame && frame.scope === scope && frame.camera === camera && same(frame.sample, sample)) return;
      frame = { scope, camera, sample };
    },'''
replace(contract,old,new)
presented=r/'🖼️last-picture/📷️presented/🪝️.ts'
old='''  const current = useCallback(() => {
    const camera = input.camera.current, sample = read(camera, input.canvas);
    if (sample !== null && owner.read(input.scope, camera, sample) !== null) return true;
    owner.retire(); return false;
  }, [owner, read, input.scope, input.camera, input.canvas]);
  return { observe, current };'''
new='''  const sample = useCallback(() => {
    const camera = input.camera.current, live = read(camera, input.canvas);
    const shown = live === null ? null : owner.read(input.scope, camera, live);
    if (shown !== null) return shown;
    owner.retire(); return null;
  }, [owner, read, input.scope, input.camera, input.canvas]);
  const current = useCallback(() => sample() !== null, [sample]);
  return { observe, current, sample };'''
replace(presented,old,new)
schema=r/'🔭️scene-schema/🟦️.ts';replace(schema,'type WorldFitRecord = {\n  readonly enabled?: boolean;','type WorldFitRecord = {\n  readonly subject?: unknown;\n  readonly enabled?: boolean;')
replace(schema,'export const parseFit = (json?: string) => parseJsonRecord<WorldFitRecord>(json);','''export const parseFit = (json?: string) => parseJsonRecord<WorldFitRecord>(json);

/** 🎯️ The producer-authored subject, used only while its exact scene remains presented. */
export function worldFitCaptureSubjectV1(fit: WorldFitRecord | null): string | null {
  const value = fit?.subject;
  return typeof value === "string" && value.trim().length > 0 && new TextEncoder().encode(value).length <= 512 ? value : null;
}''')
picture=r/'🖼️picture/🟦️.tsx';replace(picture,'import { useCallback } from "../../⚛️react-port/🟦️.ts";','import { useCallback, useLayoutEffect } from "../../⚛️react-port/🟦️.ts";')
replace(picture,'export function WorldPictureRequest({ request, onStatus }: { readonly request?: unknown; readonly onStatus: (status: WorldPictureStatus | null) => void }): null {','export function WorldPictureRequest({ request, onStatus, sourceRef }: { readonly request?: unknown; readonly onStatus: (status: WorldPictureStatus | null) => void; readonly sourceRef?: { current: (() => WorldPictureView) | null } }): null {')
replace(picture,'  usePictureDeliveryV1(request, true, getView, scheduleCapture, onStatus);','''  useLayoutEffect(() => {
    if (!sourceRef) return;
    sourceRef.current = getView;
    return () => { if (sourceRef.current === getView) sourceRef.current = null; };
  }, [sourceRef, getView]);
  usePictureDeliveryV1(request, true, getView, scheduleCapture, onStatus);''')
helper=r'''/** 🖼️ An owned, cancellable PNG from the exact presented R3F view. */
import { renderWorldPicture, type WorldPictureView } from "./🟦️.ts";

/** 🎯️ Excludes the controlled draw from presentation accounting and refuses any retired source. */
export async function captureWorldPictureV1(input: Readonly<{ read: () => WorldPictureView; canvas: HTMLCanvasElement; camera: object; current: () => boolean; signal: AbortSignal; drawing: { current: boolean }; maximumBytes: number }>): Promise<Blob | null> {
  try {
    if (input.signal.aborted || input.drawing.current || !input.current()) return null;
    const view = input.read();
    if (view.gl.domElement !== input.canvas || view.camera !== input.camera) return null;
    let rendered: Promise<Blob>;
    input.drawing.current = true;
    try { rendered = renderWorldPicture(view, { id: "capture", width: null, height: null, transparent: false, filename: "view.png" }); }
    finally { input.drawing.current = false; }
    if (input.signal.aborted) return null;
    let abort!: () => void;
    const cancelled = new Promise<null>(resolve => { abort = () => resolve(null); input.signal.addEventListener("abort", abort, { once: true }); });
    let blob: Blob | null;
    try { blob = await Promise.race([rendered, cancelled]); }
    finally { input.signal.removeEventListener("abort", abort); }
    if (!blob || input.signal.aborted || !input.current() || blob.type !== "image/png" || blob.size < 1 || blob.size > input.maximumBytes) return null;
    const latest = input.read();
    return latest.gl === view.gl && latest.scene === view.scene && latest.camera === view.camera && latest.gl.domElement === input.canvas && input.current() ? blob : null;
  } catch { return null; }
}
'''
put(r/'🖼️picture/🎯️capture.ts',helper)
shown=r/'🖼️last-picture/🪞️shown/🟦️.ts'
replace(shown,'type CameraCapture = Readonly<{ subject: string;','type CameraCapture = Readonly<{ presentation: object; subject: string;')
replace(shown,'pictureReady: boolean; capture?: () => CameraCapture | null; adopt:', 'pictureReady: boolean; capture?: () => CameraCapture | null; picture?: (current: () => boolean, signal: AbortSignal) => Promise<Blob | null>; adopt:')
replace(shown,'  const generations = new Map<() => ShownWorld3dV1 | null, string>();','  const generations = new Map<() => ShownWorld3dV1 | null, string>();\n  const captured = new WeakMap<ScopedCurrentViewV1, { read: () => ShownWorld3dV1 | null; presentation: object; pictureTaken: boolean }>();\n  const pictureInFlight = new Map<() => ShownWorld3dV1 | null, AbortController>();')
old='''      const camera = row.capture?.();
      return camera && camera.subject === scope.subject ? readScopedCurrentViewV1({ ...scope, ...camera, generation: generations.get(read) }) : null;'''
new='''      const camera = row.capture?.();
      if (!camera || camera.subject !== scope.subject || !row.pictureReady) return null;
      const { presentation, ...pose } = camera;
      const view = readScopedCurrentViewV1({ ...scope, ...pose, generation: generations.get(read) });
      if (view) captured.set(view, { read, presentation, pictureTaken: false });
      return view;'''
replace(shown,old,new)
old='''    current: (view: ScopedCurrentViewV1, shell?: HTMLElement): boolean => {
      if (shell && !shell.isConnected) return false;
      const matches = [...windows].flatMap(read => {
        const row = read();
        return row && row.drawn && row.element?.isConnected && (!shell || belongsToCaptureShell(row.element, shell)) && row.documentId === view.documentId && row.controllerId === view.controllerId && row.surfaceId === view.surfaceId && row.windowId === view.windowId ? [{ read, row }] : [];
      });
      if (matches.length !== 1) return false;
      const { read, row } = matches[0]!;
      const camera = row.capture?.();
      const current = camera && camera.subject === view.subject ? readScopedCurrentViewV1({ ...camera, documentId: row.documentId, controllerId: row.controllerId, surfaceId: row.surfaceId, windowId: row.windowId, generation: generations.get(read) }) : null;
      return !!current && scopedCurrentViewMatchesV1(view, current) && view.verticalFieldOfView === current.verticalFieldOfView && ["position", "target", "up"].every(key => view[key as "position" | "target" | "up"].every((value, i) => value === current[key as "position" | "target" | "up"][i]));
    },'''
new='''    current,
    picture: async (view: ScopedCurrentViewV1, shell: HTMLElement, signal: AbortSignal): Promise<Blob | null> => {
      if (signal.aborted || !current(view, shell)) return null;
      const owner = captured.get(view), row = owner?.read();
      if (!owner || owner.pictureTaken || pictureInFlight.has(owner.read) || !row?.picture || !row.pictureReady) return null;
      owner.pictureTaken = true;
      const controller = new AbortController(); pictureInFlight.set(owner.read, controller);
      const abort = () => controller.abort();
      const changed = () => { if (!current(view, shell)) controller.abort(); };
      signal.addEventListener("abort", abort, { once: true }); listeners.add(changed);
      try {
        if (signal.aborted) controller.abort();
        const result = await row.picture(() => !controller.signal.aborted && current(view, shell), controller.signal);
        return !controller.signal.aborted && current(view, shell) ? result : null;
      } catch { return null; }
      finally { listeners.delete(changed); signal.removeEventListener("abort", abort); if (pictureInFlight.get(owner.read) === controller) pictureInFlight.delete(owner.read); }
    },'''
assert get(shown).count(old)==1
current='''  const current = (view: ScopedCurrentViewV1, shell?: HTMLElement): boolean => {
    if (shell && !shell.isConnected) return false;
    const held = captured.get(view);
    const matches = [...windows].flatMap(read => {
      const row = read();
      return row && row.drawn && row.pictureReady && row.element?.isConnected && (!shell || belongsToCaptureShell(row.element, shell)) && row.documentId === view.documentId && row.controllerId === view.controllerId && row.surfaceId === view.surfaceId && row.windowId === view.windowId ? [{ read, row }] : [];
    });
    if (!held || matches.length !== 1 || matches[0]!.read !== held.read) return false;
    const { read, row } = matches[0]!, camera = row.capture?.();
    if (!camera || camera.presentation !== held.presentation || camera.subject !== view.subject) return false;
    const { presentation: _, ...pose } = camera;
    const live = readScopedCurrentViewV1({ ...pose, documentId: row.documentId, controllerId: row.controllerId, surfaceId: row.surfaceId, windowId: row.windowId, generation: generations.get(read) });
    return !!live && scopedCurrentViewMatchesV1(view, live) && view.verticalFieldOfView === live.verticalFieldOfView && ["position", "target", "up"].every(key => view[key as "position" | "target" | "up"].every((value, i) => value === live[key as "position" | "target" | "up"][i]));
  };
'''
replace(shown,'  return {\n    touch,',current+'  return {\n    touch,')
replace(shown,old,new)
replace(shown,'export function World3dPaintedProbe({ of, onPainted, onPresented, curvedPresentedRef }: { readonly of: object; readonly onPainted: (of: object) => void; readonly onPresented?: (camera: object, canvas: HTMLCanvasElement) => void; readonly curvedPresentedRef?: { current: (() => void) | null } }): null {','export function World3dPaintedProbe({ of, onPainted, onPresented, curvedPresentedRef, captureRendering }: { readonly of: object; readonly onPainted: (of: object) => void; readonly onPresented?: (camera: object, canvas: HTMLCanvasElement) => void; readonly curvedPresentedRef?: { current: (() => void) | null }; readonly captureRendering?: () => boolean }): null {')
replace(shown,'      if (renderer.getRenderTarget() !== null) return;','      if (renderer.getRenderTarget() !== null || captureRendering?.()) return;')
replace(shown,'  }, [scene, invalidate, curvedPresentedRef]);','  }, [scene, invalidate, curvedPresentedRef, captureRendering]);')
replace(shown,'capture?: () => CameraCapture | null; adopt: (camera: WorldParsedCameraState) => void }>;','capture?: () => CameraCapture | null; picture?: (current: () => boolean, signal: AbortSignal) => Promise<Blob | null>; adopt: (camera: WorldParsedCameraState) => void }>;')
replace(shown,'drawn, pictureReady, capture, adopt, captureScopeKey: currentScope','drawn, pictureReady, capture, picture, adopt, captureScopeKey: currentScope')
replace(shown,'pictureReady: displayed && pictureReady(), capture, adopt','pictureReady: displayed && pictureReady(), capture, picture, adopt')
root=r/'🟦️.tsx';s=get(root);s='import { sceneHostPort } from "@semio-tech/ui-react";\nimport { MEDIA_MAXIMUM_BYTES } from "../../../../🏪️store/📦️blob/🎞️media/🟦️.ts";\nimport { captureWorldPictureV1 } from "./🖼️picture/🎯️capture.ts";\nimport type { WorldPictureView } from "./🖼️picture/🟦️.ts";\n'+s;put(root,s)
replace(root,'world3dSunDomJson, worldGridShown } from "./🔭️scene-schema/🟦️.ts"','world3dSunDomJson, worldGridShown, worldFitCaptureSubjectV1 } from "./🔭️scene-schema/🟦️.ts"')
replace(root,'import { CameraRefBridge, EngagementPreviewLayer,','import { world3dLiveCameraTargetV1, CameraRefBridge, EngagementPreviewLayer,')
replace(root,'  const pictureScope = JSON.stringify([pictureDocumentId, node.controllerId, node.surfaceId, windowInstanceId, canvasDevice.attempt, canvasDevice.contextGeneration, worldProjectionSpec]);','''  const captureSubject = worldFitCaptureSubjectV1(fit);
  const capturePresentation = useMemo(() => ({ scene, presentation }), [scene, presentation]);
  const pictureSource = useRef<(() => WorldPictureView) | null>(null);
  const pictureCapture = useRef(false);
  const captureRendering = useCallback(() => pictureCapture.current, []);
  const pictureScope = JSON.stringify([pictureDocumentId, node.controllerId, node.surfaceId, windowInstanceId, canvasDevice.attempt, canvasDevice.contextGeneration, worldProjectionSpec, captureSubject]);''')
replace(root,'    scope: pictureScope, presentation, enabled:', '    scope: pictureScope, presentation: capturePresentation, enabled:')
needle='''    pictureReady: () => paintedRef.current === presentation && presentation.pointSourcesReady && (!perspectivePicture || presentedCamera.current()),
    adopt: (camera) => {'''
replacement='''    pictureReady: () => paintedRef.current === presentation && presentation.pointSourcesReady && (!perspectivePicture || presentedCamera.current()),
    captureScopeKey: capturePresentation,
    capture: () => {
      const shown = presentedCamera.sample(), camera = cameraRef.current;
      if (!captureSubject || !shown || !camera || !(camera instanceof sceneHostPort.three.PerspectiveCamera)) return null;
      const target = world3dLiveCameraTargetV1(camera);
      if (!target) return null;
      return { presentation: shown, subject: captureSubject, position: camera.position.toArray(), target, up: camera.up.toArray(), verticalFieldOfView: camera.getEffectiveFOV() * Math.PI / 180 };
    },
    picture: async (current, signal) => {
      const shown = presentedCamera.sample(), camera = cameraRef.current, read = pictureSource.current;
      if (!shown || !camera || !read) return null;
      return captureWorldPictureV1({ read, canvas: shown.canvas, camera, signal, drawing: pictureCapture, maximumBytes: MEDIA_MAXIMUM_BYTES, current: () => current() && pictureSource.current === read && presentedCamera.sample() === shown });
    },
    adopt: (camera) => {'''
replace(root,needle,replacement)
replace(root,'<WorldPictureRequest request={environment?.pictureRequest} onStatus={setPictureStatus} />','<WorldPictureRequest request={environment?.pictureRequest} onStatus={setPictureStatus} sourceRef={pictureSource} />')
replace(root,'onPresented={presentedCamera.observe} curvedPresentedRef={curvedPresentedRef} />','onPresented={presentedCamera.observe} curvedPresentedRef={curvedPresentedRef} captureRendering={captureRendering} />')
s=get(shown);s='import { WindowProgramIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";\n'+s;put(shown,s)
replace(shown,'export type ShownWorld3dV1 = Readonly<{ windowId: string;','export type ShownWorld3dV1 = Readonly<{ programId: string | null; windowId: string;')
replace(shown,'presentation: object; pictureTaken: boolean }>();','presentation: object; programId: string; pictureTaken: boolean }>();')
replace(shown,'capture: (scope: CaptureScope, shell?: HTMLElement): ScopedCurrentViewV1 | null => {\n      if (shell && !shell.isConnected) return null;','capture: (scope: CaptureScope, programId: string, shell?: HTMLElement): ScopedCurrentViewV1 | null => {\n      if (!programId || (shell && !shell.isConnected)) return null;')
replace(shown,'row && row.drawn && row.element?.isConnected && (!shell || belongsToCaptureShell(row.element, shell)) && row.documentId === scope.documentId','row && row.programId === programId && row.drawn && row.element?.isConnected && (!shell || belongsToCaptureShell(row.element, shell)) && row.documentId === scope.documentId')
replace(shown,'if (view) captured.set(view, { read, presentation, pictureTaken: false });','if (view) captured.set(view, { read, presentation, programId, pictureTaken: false });')
replace(shown,'if (!held || matches.length !== 1 || matches[0]!.read !== held.read) return false;','if (!held || matches.length !== 1 || matches[0]!.read !== held.read || matches[0]!.row.programId !== held.programId) return false;')
replace(shown,'export type CurrentViewDestinationV1 = Readonly<{ shell: HTMLElement;','export type CurrentViewDestinationV1 = Readonly<{ programId: string; shell: HTMLElement;')
replace(shown,'const keys = ["documentId", "controllerId", "surfaceId", "windowId", "subject", "photoId", "action"] as const;','const keys = ["programId", "documentId", "controllerId", "surfaceId", "windowId", "subject", "photoId", "action"] as const;')
replace(shown,'const destination = Object.freeze({ documentId: expected.documentId,','const destination = Object.freeze({ programId: expected.programId, documentId: expected.documentId,')
replace(shown,'const view = registry.capture(requested, shell);','const view = registry.capture(requested, expected.programId, shell);')
replace(shown,'  const documentId = useContext(KeptViewDocumentContext);\n  const pictured', '  const documentId = useContext(KeptViewDocumentContext);\n  const programId = useContext(WindowProgramIdContext);\n  const pictured')
replace(shown,'  const latest = useRef({ ...input, documentId });\n  latest.current = { ...input, documentId };','  const latest = useRef({ ...input, documentId, programId });\n  latest.current = { ...input, documentId, programId };')
replace(shown,'documentId: of, drawn, pictureReady, capture, picture, adopt, captureScopeKey: currentScope','documentId: of, programId: currentProgram, drawn, pictureReady, capture, picture, adopt, captureScopeKey: currentScope')
replace(shown,'if (of !== documentId || controllerId !== ownerController','if (of !== documentId || currentProgram !== programId || controllerId !== ownerController')
replace(shown,'return { windowId, surfaceId, controllerId, documentId: of, scene: held','return { programId, windowId, surfaceId, controllerId, documentId: of, scene: held')
replace(shown,'[registry, windowId, documentId, ownerController, ownerSurface, captureScopeKey]','[registry, windowId, documentId, programId, ownerController, ownerSurface, captureScopeKey]')
ownerSource=r.parent/'🏛️ShellHost/📷️current-view-owner/🟦️.ts';replace(ownerSource,'["documentId", "controllerId", "surfaceId", "windowId", "subject", "photoId", "action"] as const','["programId", "documentId", "controllerId", "surfaceId", "windowId", "subject", "photoId", "action"] as const')
reg=r/'📷️capture-contract/🧪️registry.test.ts'
replace(reg,'  let subject = scope.subject, drawn = true, lens = scope.verticalFieldOfView;','  let subject = scope.subject, drawn = true, lens = scope.verticalFieldOfView, presentation = {};')
replace(reg,'capture: () => ({ subject, position: scope.position, target: scope.target, up: scope.up, verticalFieldOfView: lens })','capture: () => ({ presentation, subject, position: scope.position, target: scope.target, up: scope.up, verticalFieldOfView: lens })')
replace(reg,'  subject = "another"; expect(registry.current(view)).toBe(false); subject = scope.subject;','  presentation = {}; expect(registry.current(view)).toBe(false);\n  const renewed = registry.capture(scope)!; expect(registry.current(renewed)).toBe(true);\n  subject = "another"; expect(registry.current(view)).toBe(false); subject = scope.subject;')
replace(reg,'  const { surfaceId, windowId, documentId, controllerId, subject, position, target, up, verticalFieldOfView } = scope;','  const { surfaceId, windowId, documentId, controllerId, subject, position, target, up, verticalFieldOfView } = scope;\n  const presentation = {};')
replace(reg,'capture: () => ({ subject, position, target, up, verticalFieldOfView }),','capture: () => ({ presentation, subject, position, target, up, verticalFieldOfView }),')
owner=r.parent/'🏛️ShellHost/📷️current-view-owner/owned-selection.test.ts';replace(owner,'  const hide = registry.show(() => ({','  const presentation = {};\n  const hide = registry.show(() => ({');replace(owner,'capture: () => ({ subject: "subject",','capture: () => ({ presentation, subject: "subject",')
owner2=r.parent/'🏛️ShellHost/📷️current-view-owner/🧪️tests/🟦️.test.ts';replace(owner2,'  const sample = () => ({ subject: "subject",','  const presentation = {};\n  const sample = () => ({ presentation, subject: "subject",')
fixture='{"base64":"iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAEUlEQVR4AWP4z8Dwn+E/w38AEPgD/fLg6NsAAAAASUVORK5CYII=","width":2,"height":1,"rgba":[255,0,0,255,0,255,0,255]}\n'
put(r/'🧪️tests/🖼️picture/capture-png.json',fixture)
test=r'''import { expect, test } from "bun:test";
import { Color, PerspectiveCamera, Scene, Vector2 } from "three";
import { PNG } from "pngjs";
import { captureWorldPictureV1 } from "../../🖼️picture/🎯️capture.ts";
import fixture from "./capture-png.json";

function setup() {
  const scene = new Scene(); scene.background = new Color("red");
  const camera = new PerspectiveCamera(50, 2), drawing = { current: false }, frames: boolean[] = [];
  let done: ((blob: Blob | null) => void) | undefined, live = true, token = {}, first = token;
  let size = new Vector2(2, 1), ratio = 1, alpha = 1;
  const canvas = { toBlob: (callback: (blob: Blob | null) => void) => { done = callback; } } as unknown as HTMLCanvasElement;
  const gl = { domElement: canvas, capabilities: { maxTextureSize: 4096 }, getPixelRatio: () => ratio, setPixelRatio: (v: number) => { ratio = v; }, getSize: (out: Vector2) => out.copy(size), setSize: (w: number, h: number) => { size = new Vector2(w, h); }, getClearAlpha: () => alpha, setClearAlpha: (v: number) => { alpha = v; }, render: () => frames.push(drawing.current) };
  const view = { gl, scene, camera, invalidate: () => {} } as never;
  const signal = new AbortController();
  const picture = () => captureWorldPictureV1({ read: () => view, canvas, camera, current: () => live && token === first, signal: signal.signal, drawing, maximumBytes: 200 << 20 });
  const deliver = () => done?.(new Blob([Buffer.from(fixture.base64, "base64")], { type: "image/png" }));
  return { picture, deliver, frames, drawing, signal, retire: () => { live = false; }, changeToken: () => { token = {}; }, };
}

test("captures the owned PNG and excludes controlled draws from presentation", async () => {
  const bytes = Buffer.from(fixture.base64, "base64"), decoded = PNG.sync.read(bytes);
  expect([decoded.width, decoded.height, ...decoded.data]).toEqual([fixture.width, fixture.height, ...fixture.rgba]);
  const source = setup(), pending = source.picture();
  expect(source.frames).toEqual([true, true]); expect(source.drawing.current).toBe(false);
  source.deliver(); const png = await pending;
  expect(png?.type).toBe("image/png"); expect(Buffer.from(await png!.arrayBuffer())).toEqual(bytes);
});

test("refuses an aborted or retired presentation while PNG encoding is outstanding", async () => {
  for (const change of ["abort", "retire", "presentation"] as const) {
    const source = setup(), pending = source.picture();
    if (change === "abort") { source.signal.abort(); expect(await pending).toBeNull(); source.deliver(); continue; }
    if (change === "retire") source.retire(); else source.changeToken();
    source.deliver(); expect(await pending).toBeNull();
  }
});
'''
put(r/'🧪️tests/🖼️picture/capture-owned.test.ts',test)
replace(reg,'const read = () => ({ documentId: scope.documentId,','const read = () => ({ programId: "program", documentId: scope.documentId,')
replace(reg,'    documentId, controllerId, surfaceId, windowId, element: previewElement,','    programId: "program", documentId, controllerId, surfaceId, windowId, element: previewElement,')
replace(reg,'const destination = { shell: outer, element: destinationElement,','const destination = { programId: "program", shell: outer, element: destinationElement,')
s=get(reg);assert s.count('registry.capture(scope)')==6;s=s.replace('registry.capture(scope)','registry.capture(scope, "program")');put(reg,s)
replace(reg,'  expect(view.verticalFieldOfView).toBe(scope.verticalFieldOfView);','  expect(view.verticalFieldOfView).toBe(scope.verticalFieldOfView);\n  expect(registry.capture(scope, "other-program")).toBeNull();')
for p in [owner,owner2]:
 replace(p,'const destination = { shell, element,','const destination = { programId: "program", shell, element,')
 replace(p,'registry.show(() => ({ documentId: "doc",','registry.show(() => ({ programId: "program", documentId: "doc",')
if os.getenv('CURRENT_VIEW_PICTURE_APPLY')=='1':
 for p,s in changes.items():p.write_text(s)
print(f'current-view picture batch validated: {len(changes)} files')
