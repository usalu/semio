import assert from "node:assert/strict";
const {plannedEdits}=await import("./compose-rotary-hammer-chisel-replay.mjs");
const files=plannedEdits.filter(([path,,code])=>path.endsWith(".rs")&&typeof code==="string");
const resolve=(id)=>files.find(([, ,code])=>code.includes("pub enum "+id+" {"))?.[2];
const interest=new Set(["AngleGrinderBlindSlot","FloorSawControlJoint","StudWelderAxial","PowerTrowelFloat","TenonerCentered","DowelJigMating","DovetailRouterSocket","CncRouterPeckBore","FinishingBoothOilWipe","CncRouterBallEngrave","GluePressLamination","ConcreteSurfaceGrind","FinishingBoothSprayFan","MillingMachineFaceMill","RotaryHammerChiselChannel"]);
function fieldsAt(source,open) {
    const result=[];
    const frame=[];
    let string=false,escaped=false,start=open+1;
    for(let i=open+1;i<source.length;i++) {
        const c=source[i];
        if(string) {
            if(escaped)escaped=false;
            else if(c==="\\")escaped=true;
            else if(c==='"')string=false;
            continue;
        }
        if(c==='"'){string=true;continue;}
        if("([{".includes(c)){frame.push(c);continue;}
        if(")]}".includes(c)){
            if(frame.length){frame.pop();continue;}
            if(c==="}"){result.push(source.slice(start,i).trim());return result.filter(Boolean);}
        }
        if(c===","&&!frame.length){
            result.push(source.slice(start,i).trim());
            start=i+1;
        }
    }
    throw Error("unclosed variant");
}
const failures=[];
let total=0;
for(const kind of ["ProcessMeasure","MeasureRecipe"]){
    const definition=resolve(kind);
    assert(definition,kind);
    const enumAt=definition.indexOf("pub enum "+kind+" {");
    for(const name of interest){
        const marker=new RegExp("\\b"+name+"\\s*\\{","g");
        marker.lastIndex=enumAt;
        const declaration=marker.exec(definition);
        if(!declaration)continue;
        const owningFields=new Set(fieldsAt(definition,marker.lastIndex-1).map(entry=>entry.match(/^([a-z_][a-z0-9_]*)\s*:/)?.[1]).filter(Boolean));
        assert(owningFields.size>2,kind+" "+name);
        for(const [path,,code] of files){
            const use=new RegExp("\\b"+kind+"::"+name+"\\s*\\{","g");
            for(const match of code.matchAll(use)){
                const open=match.index+match[0].length-1;
                const line=code.slice(0,open).split("\n").length;
                for(let field of fieldsAt(code,open)){
                    field=field.replace(/^(?:ref\s+(?:mut\s+)?|mut\s+)/,"");
                    const m=field.match(/^([a-z_][a-z0-9_]*)\s*(?::|$)/);
                    if(!m)continue;
                    total++;
                    if(!owningFields.has(m[1]))failures.push({kind,name,field:m[1],path,line});
                }
            }
        }
    }
}
for(const f of failures)console.error(JSON.stringify(f));
assert.equal(failures.length,0,total+" typed field uses scanned, see exact mismatches above");
console.log(total+" Rust named fields matched the staged original record and recipe definitions.");
