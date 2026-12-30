import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc');
export const files={query:resolve(root,'🔎️details/✏️edit/earlier_property_query.ts'),panel:resolve(root,'🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts')};
export const preimages=new Map([[files.query,'2b881451664d78383c2b13d251f2c752dc1e7c865d18063b1b0305c83e126e92'],[files.panel,'a888295a17bc8936ce72670ffd7d5fa5329b6ff32f4964cda623fcea1fde2b8d']]);
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('unit anchor '+a);return s.replace(a,()=>b)};
const resolved='{kind:"resolved";id:bigint;via:"project"|"explicit";dimension:"length"|"area"|"volume";scale10:number}';
export function querySource(s:string){
 s=replace(s,'unit:{kind:"project"}|{kind:"explicit";id:bigint}','unit:{kind:"project"}|{kind:"explicit";id:bigint}|'+resolved);
 s=replace(s,'unset(value:V|undefined):boolean;','unset(value:V|undefined):boolean;derived?(value:V|undefined):boolean;');
 return replace(s,' check();return {kind:"properties",requestId:request.requestId,revision:request.revision,product:request.product,rows,truncated:false};',` if(graph.standard==="IFC2X3"&&graph.values.derived&&rows.some(row=>row.value.kind==="quantity")){
  const index=new Map<bigint,Entity<V>>(),projects:Entity<V>[]=[];let valid=true;
  for(let i=0;i<length;i++){
   const entity=graph.entity(i);if(!entity||index.has(entity.id)){valid=false;break;}
   index.set(entity.id,entity);if(entity.name==="IFCPROJECT")projects.push(entity);
   const pending=checkpoint();if(pending)await pending;
  }
  const unitField=(entity:Entity<V>,name:string,type:string,derived=false,aggregate=false):V|undefined=>{
   if(entity.constituentCount!==1)return;const fields=catalog.attributes(entity.name);if(!fields||fields.length!==entity.args.length)return;
   const found=fields.map((f,i)=>({f,i})).filter(x=>x.f.name===name);if(found.length!==1)return;
   const {f,i}=found[0]!,t=f.typeExpr;
   if(f.derived!==derived||(aggregate?(t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==type):(t.kind!=="named"||t.name!==type)))return;
   return entity.args[i];
  };
  const specs={IFCQUANTITYLENGTH:{dimension:"length" as const,unit:"LENGTHUNIT",name:"METRE"},IFCQUANTITYAREA:{dimension:"area" as const,unit:"AREAUNIT",name:"SQUARE_METRE"},IFCQUANTITYVOLUME:{dimension:"volume" as const,unit:"VOLUMEUNIT",name:"CUBIC_METRE"}};
  const prefixes:Record<string,number>={EXA:18,PETA:15,TERA:12,GIGA:9,MEGA:6,KILO:3,HECTO:2,DECA:1,DECI:-1,CENTI:-2,MILLI:-3,MICRO:-6,NANO:-9,PICO:-12,FEMTO:-15,ATTO:-18};
  type Spec=typeof specs[keyof typeof specs];
  const read=(id:bigint,spec:Spec,via:"project"|"explicit")=>{
   const entity=index.get(id);if(!entity||entity.name!=="IFCSIUNIT")return;
   const dim=unitField(entity,"Dimensions","IFCDIMENSIONALEXPONENTS",true),type=unitField(entity,"UnitType","IFCUNITENUM"),name=unitField(entity,"Name","IFCSIUNITNAME"),prefix=unitField(entity,"Prefix","IFCSIPREFIX");
   if(dim===undefined||!graph.values.derived?.(dim)||graph.values.enumeration(type)!==spec.unit||graph.values.enumeration(name)!==spec.name||prefix===undefined)return;
   const scale10=graph.values.unset(prefix)?0:prefixes[graph.values.enumeration(prefix)??""];
   if(scale10===undefined||spec.dimension!=="length"&&scale10!==0)return;
   return {kind:"resolved" as const,id,via,dimension:spec.dimension,scale10};
  };
  let assigned:bigint[]|undefined;
  if(valid&&projects.length===1){
   const id=graph.values.reference(unitField(projects[0]!,"UnitsInContext","IFCUNITASSIGNMENT")),assignment=id===undefined?undefined:index.get(id);
   if(assignment?.name==="IFCUNITASSIGNMENT"){
    const list=graph.values.aggregate(unitField(assignment,"Units","IFCUNIT",false,true));
    if(list&&list.length>0&&list.length<=limits.container){
     const candidates:bigint[]=[],seen=new Set<bigint>();let ok=true;
     for(const value of list){const unit=graph.values.reference(value),entity=unit===undefined?undefined:index.get(unit);if(unit===undefined||seen.has(unit)||!entity||entity.name!=="IFCSIUNIT"||entity.constituentCount!==1||!graph.values.enumeration(unitField(entity,"UnitType","IFCUNITENUM"))){ok=false;break;}seen.add(unit);candidates.push(unit);const pending=checkpoint();if(pending)await pending;}
     if(ok)assigned=candidates;
    }
   }
  }
  const defaults=new Map<string,ReturnType<typeof read>>();
  if(assigned)for(const spec of Object.values(specs)){
   let candidate:ReturnType<typeof read>,count=0;
   for(const id of assigned){const entity=index.get(id)!;if(graph.values.enumeration(unitField(entity,"UnitType","IFCUNITENUM"))===spec.unit){count++;candidate=read(id,spec,"project");}const pending=checkpoint();if(pending)await pending;}
   if(count===1&&candidate)defaults.set(spec.dimension,candidate);
  }
  if(valid)for(const row of rows){
   if(row.value.kind!=="quantity")continue;const spec=specs[row.value.type as keyof typeof specs];if(!spec)continue;
   const unit=row.value.unit.kind==="explicit"?read(row.value.unit.id,spec,"explicit"):defaults.get(spec.dimension);
   if(unit)row.value={...row.value,unit};const pending=checkpoint();if(pending)await pending;
  }
 }
 check();return {kind:"properties",requestId:request.requestId,revision:request.revision,product:request.product,rows,truncated:false};`);
}
export function panelSource(s:string){
 s=replace(s,'{kind:"explicit"; id:bigint}}','{kind:"explicit"; id:bigint} | '+resolved+'}');
 s=replace(s,'projectUnit:"Project unit unresolved",','projectUnit:"Project unit unresolved", resolvedProject:"Project unit", resolvedExplicit:"Explicit unit",');
 s=replace(s,'projectUnit:"Projekteinheit ungeklärt",','projectUnit:"Projekteinheit ungeklärt", resolvedProject:"Projekteinheit", resolvedExplicit:"Explizite Einheit",');
 s=replace(s,'row.value.unit.kind !== "project" && !(row.value.unit.kind === "explicit" && idValid(row.value.unit.id))','row.value.unit.kind !== "project" && !(row.value.unit.kind === "explicit" && idValid(row.value.unit.id)) && !(row.value.unit.kind === "resolved" && idValid(row.value.unit.id) && (row.value.unit.via === "project" || row.value.unit.via === "explicit") && (row.value.unit.dimension === "length" || row.value.unit.dimension === "area" || row.value.unit.dimension === "volume") && Number.isInteger(row.value.unit.scale10) && (row.value.unit.dimension === "length" ? [-18,-15,-12,-9,-6,-3,-2,-1,0,1,2,3,6,9,12,15,18].includes(row.value.unit.scale10) : row.value.unit.scale10 === 0))');
 s=replace(s,'(row.value.unit.kind==="project"?text.projectUnit:text.explicitUnit+" #"+row.value.unit.id)',`(row.value.unit.kind==="project"?text.projectUnit:row.value.unit.kind==="explicit"?text.explicitUnit+" #"+row.value.unit.id:(row.value.unit.via==="project"?text.resolvedProject:text.resolvedExplicit)+": "+(row.value.unit.dimension==="area"?"m²":row.value.unit.dimension==="volume"?"m³":({[-18]:"a",[-15]:"f",[-12]:"p",[-9]:"n",[-6]:"µ",[-3]:"m",[-2]:"c",[-1]:"d",[0]:"",[1]:"da",[2]:"h",[3]:"k",[6]:"M",[9]:"G",[12]:"T",[15]:"P",[18]:"E"} as Record<number,string>)[row.value.unit.scale10]+"m"))`);
 return s;
}
export function updates(){const transforms=new Map([[files.query,querySource],[files.panel,panelSource]]);return new Map([...preimages].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('unit preimage '+path);return [path,transforms.get(path)!(s)] as const;}));}
export function register(){plugin({name:'earlier-unit',setup(build){for(const [path,contents] of updates()){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
