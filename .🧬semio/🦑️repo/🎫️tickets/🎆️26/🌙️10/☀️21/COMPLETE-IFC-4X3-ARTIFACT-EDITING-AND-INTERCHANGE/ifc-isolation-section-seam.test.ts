import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {source} from "./ifc-isolation-section-overlay.ts";
const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
test("isolated section range and full state restoration use the active view",()=>{
 const s=source(readFileSync(file,"utf8"));
 const take=(a:string,b:string)=>{const start=s.indexOf(a),end=s.indexOf(b,start);if(start<0||end<0)throw Error("missing function");return s.slice(start,end)};
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(take("function setSectionRange():","function resetSection():")+take("function closeIsolation(","isolate.onclick"));
 const placed={bounds:{min:[0,0,0],max:[100,100,10]}}, isolated={bounds:{min:[80,30,0],max:[90,40,10]}};
 const camera:any={yaw:3}, scope:any={model:{placed,isolation:{view:isolated,camera:{yaw:1},placedSection:{enabled:true,axis:"y",side:"negative",offset:"25"}}},camera,sectionEnabled:{checked:false},sectionAxis:{value:"x"},sectionSide:{value:"positive"},sectionOffset:{min:"",max:"",value:""},updateSectionStatus:()=>{},placedPreview:(model:any)=>model?.isolation?.view??model?.placed};
 const api=new Function("scope",`with(scope){${code};return {setSectionRange,closeIsolation}}`)(scope);
 api.setSectionRange();expect(scope.sectionOffset).toEqual({min:"80",max:"90",value:"85"});
 api.closeIsolation(scope.model);expect(scope.model.isolation).toBeUndefined();expect(scope.camera.yaw).toBe(1);expect(scope.sectionEnabled.checked).toBe(true);expect(scope.sectionAxis.value).toBe("y");expect(scope.sectionSide.value).toBe("negative");expect(scope.sectionOffset).toEqual({min:"0",max:"100",value:"25"});
});
