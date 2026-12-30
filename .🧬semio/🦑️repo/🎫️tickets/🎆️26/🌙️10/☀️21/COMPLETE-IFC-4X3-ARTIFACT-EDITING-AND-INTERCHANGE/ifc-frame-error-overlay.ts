import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const files={app:resolve(root,'app.ts'),index:resolve(root,'index.html')};
export const preimages=new Map([[files.app,'2c02b5c30b834c025a80abc3c28be9d9c4b33dc02994a76314649ded9d95d99b'],[files.index,'12263b3549aa5883a010c69050c045e6449aa4655994a0d51a6ce5090502e2b9']]);
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('frame error anchor '+a);return s.replace(a,()=>b)};
export function appSource(s:string):string {
 s=replace(s,'sectionError: "Section could not be displayed",','sectionError: "Section could not be displayed", previewFrameError: "Preview could not be drawn. Use Fit view to try again.",');
 s=replace(s,'sectionError: "Schnitt konnte nicht angezeigt werden",','sectionError: "Schnitt konnte nicht angezeigt werden", previewFrameError: "Vorschau konnte nicht gezeichnet werden. Mit Ansicht einpassen erneut versuchen.",');
 s=replace(s,'const frameStop = element<HTMLButtonElement>("frame-stop");','const frameStop = element<HTMLButtonElement>("frame-stop");\nconst previewFrameError = element("preview-frame-error");');
 s=replace(s,'let rendered: RenderedFrame | undefined;','let rendered: RenderedFrame | undefined;\nlet frameFailure: {owner:Model;view:Preview} | undefined;');
 s=replace(s,'function modelStatus(): void {',`function updateFrameFailure(): void {
  const active = frameFailure && frameFailure.owner === model && frameFailure.view === (model?.typePreview?.view ?? placedPreview(model));
  previewFrameError.hidden = !locale || !active;
  previewFrameError.textContent = locale && active ? labels[locale].previewFrameError : "";
}

function modelStatus(): void {`);
 s=replace(s,'function updateControls(): void {\n  refreshUnloadProtection();','function updateControls(): void {\n  updateFrameFailure();\n  refreshUnloadProtection();');
 s=replace(s,`  const projection = reusable?.projection ?? previewProjection(settings);
  const render = (target: CanvasRenderingContext2D, interruptible: boolean) => reusable
    ? paintPreviewFaces(target, reusable.faces, settings)
    : drawPreview(target, settings, interruptible, projection.project);
  const failed = (error: unknown) => {
    if (!section) throw error;
    rendered = undefined; pendingFrame = undefined; frame = 0; showFrameProgress();
    sectionStatus.textContent = locale ? labels[locale].sectionError : "";
  };`,`  const failed = () => {
    rendered = undefined; pendingFrame = undefined; frame = 0; protectNextFrame = false;
    pickGeneration++;
    frameFailure = {owner: current, view};
    showFrameProgress();
    updateFrameFailure();
    updatePreviewDownload();
    if (section) sectionStatus.textContent = locale ? labels[locale].sectionError : "";
  };
  let projection: ReturnType<typeof previewProjection>;
  try { projection = reusable?.projection ?? previewProjection(settings); }
  catch { failed(); return; }
  const render = (target: CanvasRenderingContext2D, interruptible: boolean) => reusable
    ? paintPreviewFaces(target, reusable.faces, settings)
    : drawPreview(target, settings, interruptible, projection.project);`);
 s=replace(s,'    rendered = { input, view, faces, width, height, pixelRatio, camera: settings.camera, section, wireframe: settings.wireframe, projection, pickIndex };','    rendered = { input, view, faces, width, height, pixelRatio, camera: settings.camera, section, wireframe: settings.wireframe, projection, pickIndex };\n    frameFailure = undefined; updateFrameFailure();');
 s=replace(s,`    if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
    showFrameProgress();
    context.clearRect(0, 0, width, height);
    const steps = render(context, false);
    try {`,`    try {
      if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
      showFrameProgress();
      context.clearRect(0, 0, width, height);
      const steps = render(context, false);`);
 s=replace(s,'} catch (error) { failed(error); return; }','} catch { failed(); return; }');
 s=replace(s,'if (!target) return;\n  const steps = render(target, true);','if (!target) { failed(); return; }\n  const steps = render(target, true);');
 s=replace(s,'}failed(error); return; }','}failed(); return; }');
 s=replace(s,`      if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
      context.clearRect(0, 0, width, height);
      context.drawImage(buffer, 0, 0);
      publish(faces);
      pendingFrame = undefined;
      if (job.queued) frame = requestAnimationFrame(draw);
      else { showFrameProgress(); updatePreviewDownload(); }`,`      try {
        if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
        context.clearRect(0, 0, width, height);
        context.drawImage(buffer, 0, 0);
        publish(faces);
        pendingFrame = undefined;
        if (job.queued) frame = requestAnimationFrame(draw);
        else { showFrameProgress(); updatePreviewDownload(); }
      } catch { failed(); }`);
 return s;
}
export function indexSource(s:string):string{return replace(s,'            <div class="camera-tools">','            <p id="preview-frame-error" role="status" hidden></p>\n            <div class="camera-tools">')}
export function updates():Map<string,string>{const out=new Map<string,string>();for(const [file,pin] of preimages){const source=readFileSync(file,'utf8');if(createHash('sha256').update(source).digest('hex')!==pin)throw Error('frame error preimage '+file);out.set(file,file===files.app?appSource(source):indexSource(source))}return out}
