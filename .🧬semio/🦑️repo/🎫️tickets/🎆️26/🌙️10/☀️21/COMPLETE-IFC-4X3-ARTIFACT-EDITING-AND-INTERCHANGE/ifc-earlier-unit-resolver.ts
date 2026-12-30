type Entity<V>={id:bigint;name:string;args:readonly V[];constituentCount:number};
type Graph<V>={readonly standard:string;readonly length:number;sourceIdentity():object;entity(index:number):Entity<V>|undefined;values:{reference(v:V|undefined):bigint|undefined;aggregate(v:V|undefined):readonly V[]|undefined;enumeration(v:V|undefined):string|undefined;unset(v:V|undefined):boolean;derived(v:V|undefined):boolean}};
type Field={name:string;derived:boolean;typeExpr:{kind:string;name?:string;aggregate?:string;lower?:number|null;item?:{kind:string;name?:string}}};
type Kind='length'|'area'|'volume';
type Unit={kind:Kind;unit:bigint;power:1|2|3;scale10:number;source:'project'|'explicit'};
const dimensions:Record<string,{kind:Kind;power:1|2|3;unit:string;name:string}>={IFCQUANTITYLENGTH:{kind:'length',power:1,unit:'LENGTHUNIT',name:'METRE'},IFCQUANTITYAREA:{kind:'area',power:2,unit:'AREAUNIT',name:'SQUARE_METRE'},IFCQUANTITYVOLUME:{kind:'volume',power:3,unit:'VOLUMEUNIT',name:'CUBIC_METRE'}};
const prefixes:Record<string,number>={EXA:18,PETA:15,TERA:12,GIGA:9,MEGA:6,KILO:3,HECTO:2,DECA:1,DECI:-1,CENTI:-2,MILLI:-3,MICRO:-6,NANO:-9,PICO:-12,FEMTO:-15,ATTO:-18};

/** 📏 Resolve one IFC2x3 quantity's explicit or uniquely assigned SI unit without changing its value. */
export async function resolveQuantityUnit<V>(graph:Graph<V>,attributes:(name:string)=>readonly Field[]|undefined,quantity:bigint,check:()=>void,yieldControl:()=>Promise<void>):Promise<Unit|undefined>{
 if(graph.standard!=='IFC2X3'||!Number.isSafeInteger(graph.length)||graph.length<1||graph.length>1000000||quantity<1n)return;
 const identity=graph.sourceIdentity(),length=graph.length,entities=new Map<bigint,Entity<V>>(),projects:Entity<V>[]=[];
 const guard=()=>{check();if(graph.sourceIdentity()!==identity||graph.length!==length)throw Error('ifc.units.stale');};
 guard();
 for(let i=0;i<length;i++){
  const entity=graph.entity(i);if(!entity||entity.id<1n||entities.has(entity.id))return;
  entities.set(entity.id,entity);if(entity.name==='IFCPROJECT')projects.push(entity);
  if((i+1)%256===0){guard();await yieldControl();guard();}
 }
 const field=(entity:Entity<V>,name:string,type:string,derived=false,aggregate=false):V|undefined=>{
  if(entity.constituentCount!==1)return;
  const fields=attributes(entity.name);if(!fields||fields.length!==entity.args.length)return;
  const found=fields.map((f,i)=>({f,i})).filter(x=>x.f.name===name);if(found.length!==1)return;
  const {f,i}=found[0]!,t=f.typeExpr;
  if(f.derived!==derived||(aggregate?(t.kind!=='aggregate'||t.aggregate!=='SET'||t.lower!==1||t.item?.kind!=='named'||t.item.name!==type):(t.kind!=='named'||t.name!==type)))return;
  return entity.args[i];
 };
 const q=entities.get(quantity),d=q&&dimensions[q.name];if(!q||!d)return;
 const raw=field(q,'Unit','IFCNAMEDUNIT');if(raw===undefined)return;
 const explicit=graph.values.reference(raw),isProject=graph.values.unset(raw);
 if(!isProject&&explicit===undefined)return;
 const read=(id:bigint,source:'project'|'explicit'):Unit|undefined=>{
  const unit=entities.get(id);if(!unit||unit.name!=='IFCSIUNIT')return;
  const dim=field(unit,'Dimensions','IFCDIMENSIONALEXPONENTS',true),type=field(unit,'UnitType','IFCUNITENUM'),prefix=field(unit,'Prefix','IFCSIPREFIX'),name=field(unit,'Name','IFCSIUNITNAME');
  if(dim===undefined||!graph.values.derived(dim)||graph.values.enumeration(type)!==d.unit||graph.values.enumeration(name)!==d.name||prefix===undefined)return;
  const exponent=graph.values.unset(prefix)?0:prefixes[graph.values.enumeration(prefix)??''];if(exponent===undefined||d.power!==1&&exponent!==0)return;
  return {kind:d.kind,unit:id,power:d.power,scale10:exponent*d.power,source};
 };
 if(explicit!==undefined){const result=read(explicit,'explicit');guard();return result;}
 if(projects.length!==1)return;
 const assignmentId=graph.values.reference(field(projects[0]!,'UnitsInContext','IFCUNITASSIGNMENT')),assignment=assignmentId===undefined?undefined:entities.get(assignmentId);
 if(!assignment||assignment.name!=='IFCUNITASSIGNMENT')return;
 const list=graph.values.aggregate(field(assignment,'Units','IFCUNIT',false,true));if(!list||list.length<1||list.length>65536)return;
 let result:Unit|undefined;const seen=new Set<bigint>();
 for(let i=0;i<list.length;i++){
  const id=graph.values.reference(list[i]);if(id===undefined||seen.has(id))return;seen.add(id);
  const unit=entities.get(id);if(!unit||unit.name!=='IFCSIUNIT'||unit.constituentCount!==1)return;
  const type=graph.values.enumeration(field(unit,'UnitType','IFCUNITENUM'));if(!type)return;
  if(type===d.unit){if(result)return;result=read(id,'project');if(!result)return;}
  if((i+1)%256===0){guard();await yieldControl();guard();}
 }
 guard();return result;
}
