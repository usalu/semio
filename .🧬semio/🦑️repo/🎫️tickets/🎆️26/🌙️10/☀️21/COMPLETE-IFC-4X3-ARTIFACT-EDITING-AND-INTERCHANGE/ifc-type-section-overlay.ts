import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";

const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(sha(before),"2b55da10a378adec63452175c27e60e8743671e6355de183c7a869bb3a59df63");
let next=before;
function replace(old:string,value:string):void {
  assert.equal(next.split(old).length,2,old);
  next=next.replace(old,value);
}
replace('source: ModelSource; placed: Preview; typePreview?: { id: string; view: Preview; placedCamera: Camera };',
  'source: ModelSource; placed: Preview; typePreview?: { id: string; view: Preview; placedCamera: Camera; placedSection: SectionSettings };');
replace('sectionControls.hidden = source?.edition !== "IFC4X3_ADD2" || !!model?.typePreview || !placedPreview(model)?.meshes.length;',
  'sectionControls.hidden = source?.edition !== "IFC4X3_ADD2" || !(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;');
replace('  const bounds = model?.placed.bounds;\n  if (!bounds) return;\n  const axis = sectionAxis.value',
  '  const bounds = (model?.typePreview?.view ?? model?.placed)?.bounds;\n  if (!bounds) return;\n  const axis = sectionAxis.value');
replace(`function closeTypePreview(current: Model): void {
  if (!current.typePreview) return;
  Object.assign(camera, current.typePreview.placedCamera);
  current.typePreview = undefined;
  invalidatePreviewFrame();
}`,`type SectionSettings = { enabled: boolean; axis: string; side: string; offset: string };

function openSectionForType(current: Model, id: string, view: Preview): void {
  const placedSection = {
    enabled: sectionEnabled.checked,
    axis: sectionAxis.value,
    side: sectionSide.value,
    offset: sectionOffset.value,
  };
  current.typePreview = { id, view, placedCamera: { ...camera }, placedSection };
  resetSection();
}

function closeTypePreview(current: Model): void {
  const preview = current.typePreview;
  if (!preview) return;
  Object.assign(camera, preview.placedCamera);
  current.typePreview = undefined;
  const { enabled, axis, side, offset } = preview.placedSection;
  sectionEnabled.checked = enabled;
  sectionAxis.value = axis;
  sectionSide.value = side;
  setSectionRange();
  sectionOffset.value = offset;
  updateSectionStatus();
  invalidatePreviewFrame();
}`);
replace('    current.typePreview = { id, view, placedCamera: { ...camera } };','    openSectionForType(current, id, view);');
replace('  if (current.source.edition === "IFC4X3_ADD2" && !current.typePreview && sectionEnabled.checked) {',
  '  if (current.source.edition === "IFC4X3_ADD2" && sectionEnabled.checked && (current.typePreview?.view ?? placedPreview(current))?.meshes.length) {');
export const updates=new Map([[app,next]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:sha(before),after:sha(next),bytes:Buffer.byteLength(next)}];
if(import.meta.main) {
  const output=process.argv[2];
  if(output)await Bun.write(output,next);
  console.log(JSON.stringify({version:1,scope:"ifc-standalone-type-sections",files:plan},null,2));
}
