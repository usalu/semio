import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { applyEdits,modify } from "jsonc-parser";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/";
const updates=[];
const fields={radius:"bitRadius",pointAngle:"pointAngle",flutedDepth:"flutedDepth",stroke:"strokeDepth",boreDepth:"blindDepth",remainingWeb:"remainingWeb",clearance:"clearance"};
const length=(id,en,de,value,min,max,step,unit="length")=>({id,label:{en,de},value,min,max,step,unit});
const deg=degrees=>degrees*Math.PI/180;
const replace=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b);};
const string=JSON.stringify;
const pack=value=>{
  const b=Buffer.from(value), header=[];
  let length=b.length;
  while(length>=128){header.push(length%128+128);length=Math.floor(length/128);}
  return Buffer.concat([Buffer.from([...header,length]),b]);
};
for(const [dir, machineId, capId, angle, flute] of [
  ["🔩️metal","pillarDrill","bore",118,0.055],["🤖️robotic","drillingRobot","drill",135,0.035]
]){
  const source=root+dir+"/🦀️.rs", manifestPath=root+dir+"/🧩️component/🔣️.json", packPath=root+dir+"/🧩️component/🛂️.descriptor.semio";
  const [before,text,packed]=await Promise.all([readFile(source,"utf8"),readFile(manifestPath,"utf8"),readFile(packPath)]);
  const desc=JSON.parse(text), get=key=>desc[key].topicContributions.find(row=>row.payload?.machinesJson).payload;
  const previous=get("contributions").machinesJson;
  assert.equal(get("manifest").machinesJson,previous);
  const catalog=JSON.parse(previous), machine=catalog.find(row=>row.id===machineId), at=machine.capabilities.findIndex(cap=>cap.id===capId);
  assert(at>=0);
  const cap=machine.capabilities[at];
  const oldStroke=cap.recipe.depth;
  assert.equal(cap.recipe.recipe,"boreDrill");
  const original=structuredClone(cap);
  const added=[
    length("pointAngle","Included Point Angle","Spitzenwinkel",deg(angle),deg(100),deg(160),deg(1),"angle"),
    length("flutedDepth","Usable Flute Depth","Nutzbare Spannutlänge",flute,0.005,0.12,0.001),
    length("blindDepth","Full-Diameter Depth","Bohrtiefe bei vollem Durchmesser",0.012,0.001,0.08,0.001),
    length("remainingWeb","Remaining Web","Restwandstärke",0.002,0.0005,0.03,0.0005),
    length("clearance","Breakthrough Clearance","Durchbruchfreiraum",0.0005,0.0001,0.004,0.0001),
  ];
  const tiltRules=new Set(["wristSingularity","toolTiltRecommended","toolTiltLimit"]);
  const convert=through=>{
    const row=structuredClone(original);
    if(!through)row.id="blindBore";
    row.label=through?{en:"Through Pilot",de:"Durchgangsbohrung"}:{en:"Blind Bore",de:"Sackloch"};
    row.description=through?{en:"Feeds the twist drill until the full diameter clears the far face.",de:"Führt den Spiralbohrer bis zum vollständigen Durchbruch."}:
      {en:"Drills to full diameter above a conical floor and preserves the remaining web.",de:"Bohrt bis zum vollen Durchmesser über einer kegelförmigen Spitze mit verbleibender Restwand."};
    row.recipe={recipe:"twistDrill",...fields,through,requiredMaterial:"mildSteel"};
    row.parameters=row.parameters.filter(p=>p.id!=="toolTilt").map(p=>p.id===oldStroke?{...p,id:"strokeDepth",label:{en:"Spindle Stroke",de:"Spindelhub"}}:p);
    row.parameters.splice(2,0,...added);
    row.rules=row.rules.filter(rule=>!tiltRules.has(rule.id)&&(through||rule.id!=="stockHeight")).map(rule=>({
      ...rule,
      left:rule.left.id===oldStroke?{...rule.left,id:through?"flutedDepth":"blindDepth"}:rule.left,
      right:rule.right.id===oldStroke?{...rule.right,id:"strokeDepth"}:rule.right,
    }));
    return row;
  };
  const pilots=[convert(true),convert(false)];
  machine.capabilities.splice(at,1,...pilots);
  const machineAt=before.indexOf('machine("'+machineId+'"');
  const begin=before.indexOf('            capability("'+capId+'"',machineAt);
  const end=before.indexOf("            capability(",begin+1);
  assert(machineAt>=0&&begin>machineAt&&end>begin);
  const old=before.slice(begin,end);
  const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  const parameterEntry=({id,label,value,min,max,step,unit})=>{
    const prefix=unit==="angle"?"parameter(":"length(";
    return prefix+string(id)+", ("+string(label.en)+", "+string(label.de)+"), "+value+", "+
      (unit==="angle"?"ParameterUnit::Angle, ":"")+[min,max,step].join(", ")+")";
  };
  const authored=pilots.map((row,index)=>{
    const through=index===0;
    let code=old;
    const en=string(original.label.en), de=string(original.label.de);
    code=replace(code,'"'+capId+'", ('+en+', '+de+')',string(row.id)+", ("+string(row.label.en)+", "+string(row.label.de)+")");
    code=replace(code,'('+string(original.description.en)+', '+string(original.description.de)+')','('+string(row.description.en)+', '+string(row.description.de)+')');
    const oldRecipe='MeasureRecipe::BoreDrill { radius: s("bitRadius"), depth: s("'+oldStroke+'") }';
    const newRecipe="MeasureRecipe::TwistDrill { "+Object.entries(fields).map(([field,id])=>snake(field)+": s("+string(id)+")").join(", ")+
      ", through: "+through+", required_material: StockMaterial::MildSteel }";
    code=replace(code,oldRecipe,newRecipe);
    const oldParam=code.match(new RegExp('length\\("'+oldStroke+'", \\("[^"]+", "[^"]+"\\), [0-9.]+, [0-9.]+, [0-9.]+, [0-9.]+\\)'));
    assert(oldParam,oldStroke);
    const stroke=row.parameters.find(p=>p.id==="strokeDepth");
    code=replace(code,oldParam[0],parameterEntry(stroke)+", "+added.map(parameterEntry).join(", "));
    code=replace(code,'slenderness("'+oldStroke+'"','slenderness("'+(through?"flutedDepth":"blindDepth")+'"');
    const stockRule='vec![error("stockHeight", stock(Height), AtMost, param("'+oldStroke+'"), 1.0, TOO_TALL)]';
    code=through?replace(code,stockRule,'vec![error("stockHeight", stock(Height), AtMost, param("strokeDepth"), 1.0, TOO_TALL)]'):
      replace(code,stockRule+', ',"");
    return code;
  }).join("");
  let after=before.slice(0,begin)+authored+before.slice(end);
  if(!after.split("\n").find(l=>l.startsWith("use ")&&l.includes("StockMaterial"))){
    const imports=after.split("\n").find(l=>l.startsWith("use ")&&l.includes("MeasureRecipe"));
    assert(imports);
    after=replace(after,imports,imports.replace("MeasureRecipe","MeasureRecipe, StockMaterial"));
  }
  if(dir==="🤖️robotic")after=replace(after,"if matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. })",
    "if matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. } | MeasureRecipe::TwistDrill { .. })");
  assert(after.includes('required_material: StockMaterial::MildSteel'));
  const published=string(catalog);
  assert.equal(text.split(string(previous)).length,3);
  const bytes=pack(previous),offset=packed.indexOf(bytes);
  assert(offset>=0&&packed.indexOf(bytes,offset+bytes.length)===-1);
  updates.push([source,before,after],[manifestPath,text,text.replaceAll(string(previous),string(published))],
    [packPath,packed,Buffer.concat([packed.subarray(0,offset),pack(published),packed.subarray(offset+bytes.length)])]);
}

const inventory=root+"🧪️tests/🧫️fixtures/🔣️.json";
const before=await readFile(inventory,"utf8");
let fixture=before;
for(const [id,machine,first] of [["metal","pillarDrill","bore"],["robotic","drillingRobot","drill"]]){
  const catalog=JSON.parse(fixture);
  const index=catalog.findIndex(row=>row.catalogId===id);
  const j=catalog[index].machineIds.indexOf(machine);
  const ids=catalog[index].capabilityIds,position=ids.indexOf(machine+"."+first);
  assert(j>=0&&position>=0);
  const edit=(path,value,insert=false)=>fixture=applyEdits(fixture,modify(fixture,path,value,{isArrayInsertion:insert}));
  edit([index,"capabilityCounts",j],catalog[index].capabilityCounts[j]+1);
  edit([index,"capabilityIds",position+1],machine+".blindBore",true);
}
updates.push([inventory,before,fixture]);
if(Bun.argv.includes("--apply")){
  for(const [path,before] of updates)assert.deepEqual(await readFile(path,typeof before==="string"?"utf8":undefined),before,path);
  for(const [path,before,after] of updates){
    assert.deepEqual(await readFile(path,typeof before==="string"?"utf8":undefined),before,path);
    await writeFile(path,after);
  }
}
console.log("Verified two machine-specific through pilots and blind bores in "+updates.length+" catalogue projections");
