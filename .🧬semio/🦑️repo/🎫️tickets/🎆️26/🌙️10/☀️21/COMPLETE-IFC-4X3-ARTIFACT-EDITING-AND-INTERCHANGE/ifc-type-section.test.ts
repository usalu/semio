import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {Plane,Vector3} from "three";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import cases from "./ifc-type-section-cases.json";
import schema from "./ifc-type-section.schema.json";
import Ajv from "ajv/dist/2020";

const source=readFileSync(process.env.IFC_TYPE_SECTION_SOURCE??resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),"utf8");
const part=(start:string,end:string)=>{const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error(start);return source.slice(a,b);};
const code=new Bun.Transpiler({loader:"ts"}).transformSync(
  'const placedPreview=owner=>owner.placed;const {model,sectionEnabled,sectionAxis,sectionSide,sectionOffset,sectionStatus}=scene; const locale="en",camera={}; const invalidatePreviewFrame=()=>scene.invalidations++; const resetMeasurement=()=>{};' +
  part("function sectionFocusOffset(","function invalidatePreviewFrame(") +
  part(source.includes("type SectionSettings =")?"type SectionSettings =":"function closeTypePreview(","typePreviewButton.onclick") +
  part("function activeSection(","async function sectionSelectionBounds(") +
  'return {resetSection,activeSection,closeTypePreview,openSectionForType:typeof openSectionForType==="function"?openSectionForType:undefined};',
);
test("type clipping uses mapped bounds and restores placed section controls",()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  const dom=new JSDOM('<input id="enabled" type="checkbox"><select id="axis"><option>x</option><option>y</option><option>z</option></select><select id="side"><option>positive</option><option>negative</option></select><input id="offset" type="range" step="any"><output id="status"></output>');
  try {
    const doc=dom.window.document;
    const sectionEnabled=doc.querySelector<HTMLInputElement>("#enabled")!;
    const sectionAxis=doc.querySelector<HTMLSelectElement>("#axis")!;
    const sectionSide=doc.querySelector<HTMLSelectElement>("#side")!;
    const sectionOffset=doc.querySelector<HTMLInputElement>("#offset")!;
    const sectionStatus=doc.querySelector<HTMLOutputElement>("#status")!;
    const model={source:{edition:"IFC4X3_ADD2"},placed:{bounds:cases.placed.bounds,meshes:[{}]},typePreview:undefined};
    const scene={model,sectionEnabled,sectionAxis,sectionSide,sectionOffset,sectionStatus,invalidations:0};
    const control=Function("scene",code)(scene);
    control.resetSection();
    sectionEnabled.checked=true;
    sectionAxis.value=cases.placed.axis;
    sectionSide.value=cases.placed.side;
    sectionOffset.value=String(cases.placed.offset);
    const previous=control.activeSection(model);
    expect(previous).toEqual({axis:"z",side:"negative",offset:4});
    expect(typeof control.openSectionForType).toBe("function");
    const id="4003",view={bounds:cases.type.bounds,meshes:[{}]};
    control.openSectionForType(model,id,view);
    expect(control.activeSection(model)).toBeUndefined();
    expect(sectionOffset.min).toBe("2");
    expect(sectionOffset.max).toBe("6");
    sectionEnabled.checked=true;
    const plane=control.activeSection(model);
    expect(plane).toEqual({axis:cases.type.axis,side:cases.type.side,offset:cases.type.offset});
    const independent=new Plane(new Vector3(1,0,0),-cases.type.offset);
    for(const point of [cases.inside,cases.outside]) {
      expect(point[0]!>=plane.offset).toBe(independent.distanceToPoint(new Vector3(...point))>=0);
    }
    control.closeTypePreview(model);
    expect(control.activeSection(model)).toEqual(previous);
    expect(sectionOffset.min).toBe("-30");
    expect(sectionOffset.max).toBe("30");
    expect(scene.invalidations).toBe(1);
    control.openSectionForType(model,id,{...view,meshes:[]});
    sectionEnabled.checked=true;
    expect(control.activeSection(model)).toBeUndefined();
  } finally { dom.window.close(); }
});
