/** 🏭️ Handwritten Process3d semantic table mapping and queryable exact scalar words. */
import type{SqliteDatabase,SqliteRow,SqliteValue}from"@semio-tech/framework/io/sqlite-snapshot";
import{ArtifactSqliteProjection,artifactSqliteTables,artifactSqliteCheckpoint,artifactSqliteOrderedRowsControlled,type ArtifactSqliteOptions}from"@semio-tech/framework/io/sqlite-snapshot/artifact";
import {encodeIeee754Cells,readBinary64,type Ieee754Cell,type Ieee754Column} from "@semio-tech/framework/io/sqlite-snapshot/ieee754";
import {parseBinary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import { parseProcess3dSnapshot, parseProcess3dMeasureRecipe, parseProcess3dMeasure } from "../../../🧬️schema/📸️snapshot/🟦️.ts";
import type{Process3dSnapshot,Process3dPose,Process3dWorkingSolid,Process3dMeasureRecipe,Process3dMeasure,Process3dStep,Process3dCapability,Process3dRuleOperand,ArtifactChildHandle,StockQuantity}from"../../../🧬️schema/📸️snapshot/🟦️.ts";
import sql from"./🗄️.sql"with{type:"text"};
import { processSqliteLayout } from "./schema-layout";
import { processSqliteVariant, projectProcessSqliteFields, readProcessSqliteFields } from "./🧬️projection/🟦️.ts";
const layout = processSqliteLayout(sql);
const tables = layout.map(table => table.name);
const widths = layout.map(table => table.width);
const tableIndices = new Map(tables.map((name, index) => [name, index]));
const columns: Readonly<Record<number, readonly Ieee754Column[]>> = Object.fromEntries(layout.flatMap((table, index) => table.floats.length ? [[index, table.floats]] : []));
function tableIndex(name:string):number{const index=tableIndices.get(name);if(index===undefined)throw Error("Unknown Process3d SQLite table");return index}
function bits(v:Binary64):Binary64{return parseBinary64(v)}
function f(row:SqliteRow,n:number,table:number):Binary64{return readBinary64(row,n,columns[table]!)}
function t(row:SqliteRow,n:number):string{const v=row.values[n];if(typeof v!=="string")throw Error("Process3d TEXT required");return v}
function i(row:SqliteRow,n:number):bigint{const v=row.values[n];if(typeof v!=="bigint")throw Error("Process3d INTEGER required");return v}
function optional(row:SqliteRow,n:number):string|undefined{return row.values[n]===null?undefined:t(row,n)}
function pose(row:SqliteRow):Process3dPose{return{position:[f(row,2,1),f(row,3,1),f(row,4,1)],axis:[f(row,5,1),f(row,6,1),f(row,7,1)],angle:f(row,8,1)}}
function child(row:SqliteRow,n:number):ArtifactChildHandle{return{childId:t(row,n),target:{artifactId:t(row,n+1),dialect:{artifactKind:t(row,n+2),standard:t(row,n+3),subset:t(row,n+4)}}}}
async function forecast(s:Process3dSnapshot,options:ArtifactSqliteOptions):Promise<number>{let count=9,units=0;const add=(n:number)=>{count+=n;if(!Number.isSafeInteger(count)||count>(options.maxRows??1_000_000))throw Error("Process3d row limit")};add(s.toolSolids.length);for(const m of s.workshop.machines){add(1);for(const c of m.capabilities){add(2+c.parameters.length);for(const r of c.rules)add(3+Number(r.left.operand==="constant")+Number(r.right.operand==="constant"));if(++units%256===0)await artifactSqliteCheckpoint(options,"projectSnapshot",units,0)}}for(const step of s.stepPayloads){const variant=processSqliteVariant("measure",step.measure.measure);add(3+Number(variant.pose===true)+Number(step.origin!==undefined)+(variant.solid?2:0)+(variant.route?(step.measure as {path:unknown[]}).path.length:0));if(++units%256===0)await artifactSqliteCheckpoint(options,"projectSnapshot",units,0)}return count}
/** 📤️ Project only the concrete parent's authored entities. */
export async function process3dSnapshotToSqliteDatabase(s:Process3dSnapshot,options:ArtifactSqliteOptions={}):Promise<SqliteDatabase>{
 await artifactSqliteCheckpoint(options,"projectSnapshot",0,0);const total=await forecast(s,options);const out=await ArtifactSqliteProjection.create(sql,options);out.checkRowsAdditional(total);
 const put=(n:number,cells:readonly Ieee754Cell[])=>out.insert(tables[n]!,columns[n]?encodeIeee754Cells([0n,...cells],columns[n]!,options.maxColumns??1024).slice(1):cells as readonly SqliteValue[]);
 const poseRow=(n:number,owner:bigint,p:Process3dPose)=>put(n,[owner,bits(p.position[0]),bits(p.position[1]),bits(p.position[2]),bits(p.axis[0]),bits(p.axis[1]),bits(p.axis[2]),bits(p.angle)]);
 const childRow=(n:number,owner:bigint,c:ArtifactChildHandle,order?:number)=>put(n,[owner,...(order===undefined?[]:[BigInt(order)]),c.childId,c.target.artifactId,c.target.dialect.artifactKind,c.target.dialect.standard,c.target.dialect.subset]);
 const solid=async(v:Process3dWorkingSolid)=>{const id=await put(4,[v.kind]);switch(v.kind){case"box":await put(5,[id,bits(v.width),bits(v.depth),bits(v.height)]);break;case"cylinder":await put(6,[id,bits(v.radius),bits(v.height)]);break;case"frustum":await put(42,[id,bits(v.bottomRadius),bits(v.topRadius),bits(v.height)]);break;case"sphere":await put(7,[id,bits(v.radius)]);break;case"importedMesh":await put(8,[id,v.meshUrl]);break;case"importedSolid":await put(9,[id,v.brepPack]);break;case"reference":await put(10,[id,v.referenceId]);break;default:throw Error("Process3d unknown solid")};return id};
 const recipe=async(id:bigint,v:Process3dMeasureRecipe)=>{const variant=processSqliteVariant("recipe",v.recipe);await put(tableIndex(variant.table),[id,...projectProcessSqliteFields(variant,v)])};
 const operand=async(rule:bigint,order:number,v:Process3dRuleOperand)=>{const name=v.operand==="parameter"?v.id:v.operand==="constant"?"":v.quantity;const id=await put(35,[rule,BigInt(order),v.operand,name]);if(v.operand==="constant")await put(36,[id,bits(v.value)])};
 const doc=await put(0,[s.stockId,s.stockLabel]);await poseRow(1,doc,s.stockPose);const stock=await put(2,[doc,s.stockPayload.id,s.stockPayload.label,s.stockPayload.material??null]);await poseRow(3,stock,s.stockPayload.pose);await put(11,[stock,await solid(s.stockPayload.solid)]);await childRow(29,doc,s.stockSolid);await childRow(30,doc,s.steps);
 for(const [n,m] of s.workshop.machines.entries()){
  const id=await put(12,[doc,BigInt(n),m.id,m.label.en,m.label.de,m.description.en,m.description.de,m.iconId,m.catalogId??null]);
  for(const [n,c] of m.capabilities.entries()){
   const cap=await put(13,[id,BigInt(n),c.id,c.label.en,c.label.de,c.description.en,c.description.de,c.iconId,c.recipe.recipe,bits(c.duration.setupSeconds),bits(c.duration.secondsPerCubicMeter)]);
   await recipe(cap,c.recipe);
   for(const [n,p] of c.parameters.entries())await put(20,[cap,BigInt(n),p.id,p.label.en,p.label.de,bits(p.value),p.unit,bits(p.min),bits(p.max),bits(p.step)]);
   for(const [n,r] of c.rules.entries()){
    const rule=await put(21,[cap,BigInt(n),r.id,r.comparison,r.severity,bits(r.factor),bits(r.margin),r.message.en,r.message.de]);
    await operand(rule,0,r.left);await operand(rule,1,r.right);
   }
  }
 }
 for(const [n,step] of s.stepPayloads.entries()){
  const id=await put(22,[doc,BigInt(n),step.id,step.label,step.input,step.enabled?1n:0n]);
  if(step.origin!==undefined)await put(23,[id,step.origin.machineId,step.origin.capabilityId]);
  const measure=await put(24,[id,step.measure.measure]),variant=processSqliteVariant("measure",step.measure.measure);
  if(variant.pose)await poseRow(28,measure,(step.measure as {pose:Process3dPose}).pose);
  const values=projectProcessSqliteFields(variant,step.measure);
  if(variant.solid){const shape=(step.measure as unknown as Record<string,Process3dWorkingSolid>)[variant.solid]!;await put(tableIndex(variant.table),[measure,await solid(shape)])}
  else {
   const row=await put(tableIndex(variant.table),[measure,...values]);
   if(variant.route)for(const [order,point] of (step.measure as {path:[Binary64,Binary64][]}).path.entries())await put(tableIndex(variant.route),[row,BigInt(order),bits(point[0]),bits(point[1])]);
  }
 }
 for(const[n,c]of s.toolSolids.entries())await childRow(31,doc,c,n);await artifactSqliteCheckpoint(options,"projectSnapshot",total,total);return out.finish()
}
class Rows{
 readonly ids:Map<bigint,SqliteRow>[]=[];readonly groups:Map<bigint,SqliteRow[]>[]=[];
 private readonly options:ArtifactSqliteOptions;
 private constructor(options:ArtifactSqliteOptions){this.options=options;}
 static async create(d:SqliteDatabase,options:ArtifactSqliteOptions):Promise<Rows>{const values=await artifactSqliteTables(d,sql,options),out=new Rows(options);let seen=0;for(let n=0;n<values.length;n++){const ids=new Map<bigint,SqliteRow>(),groups=new Map<bigint,SqliteRow[]>();out.ids.push(ids);out.groups.push(groups);for(const row of values[n]!){if(row.rowid<=0n||i(row,0)!==row.rowid||row.values.length!==widths[n]||ids.has(row.rowid))throw Error("Process3d alias/width differs");ids.set(row.rowid,row);const owner=n===0||n===4?0n:i(row,1);const group=groups.get(owner)??[];group.push(row);groups.set(owner,group);if(++seen%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",seen,0)}}return out}
 private consume(n:number,row:SqliteRow):SqliteRow{if(!this.ids[n]!.delete(row.rowid))throw Error("Process3d repeated entity ownership");return row}
 one(n:number,parent:bigint,required=true):SqliteRow|undefined{const rows=this.groups[n]!.get(parent)??[];this.groups[n]!.delete(parent);if(rows.length>1||required&&rows.length!==1)throw Error("Process3d singleton cardinality differs");return rows.length?this.consume(n,rows[0]!):undefined}
 async list(n:number,parent:bigint):Promise<SqliteRow[]>{const rows=this.groups[n]!.get(parent)??[];this.groups[n]!.delete(parent);const sorted=await artifactSqliteOrderedRowsControlled(rows,2,this.options);return sorted.map(row=>this.consume(n,row))}
 solid(id:bigint):Process3dWorkingSolid{const row=this.ids[4]!.get(id);if(!row)throw Error("Process3d missing or repeated solid");this.consume(4,row);const kind=t(row,1);switch(kind){case"box":{const r=this.one(5,id)!;return{kind,width:f(r,2,5),depth:f(r,3,5),height:f(r,4,5)}}case"cylinder":{const r=this.one(6,id)!;return{kind,radius:f(r,2,6),height:f(r,3,6)}}case"frustum":{const r=this.one(42,id)!;return{kind,bottomRadius:f(r,2,42),topRadius:f(r,3,42),height:f(r,4,42)}}case"sphere":return{kind,radius:f(this.one(7,id)!,2,7)};case"importedMesh":return{kind,meshUrl:t(this.one(8,id)!,2)};case"importedSolid":return{kind,brepPack:t(this.one(9,id)!,2)};case"reference":return{kind,referenceId:t(this.one(10,id)!,2)};default:throw Error("Process3d solid variant differs")}}
 recipe(id:bigint,recipe:string):Process3dMeasureRecipe{const variant=processSqliteVariant("recipe",recipe),table=tableIndex(variant.table),row=this.one(table,id)!;return parseProcess3dMeasureRecipe({recipe,...readProcessSqliteFields(variant,row,index=>f(row,index,table))})}
 async measure(id:bigint,name:string):Promise<Process3dMeasure>{
  const variant=processSqliteVariant("measure",name),table=tableIndex(variant.table),row=this.one(table,id)!,value:Record<string,unknown>={measure:name,...readProcessSqliteFields(variant,row,index=>f(row,index,table))};
  if(variant.pose)value.pose=pose(this.one(28,id)!);
  if(variant.solid)value[variant.solid]=this.solid(i(row,2));
  if(variant.route){const route=tableIndex(variant.route);value.path=(await this.list(route,row.rowid)).map(point=>[f(point,3,route),f(point,4,route)])}
  return parseProcess3dMeasure(value);
 }
 finish():void{if(this.ids.some(rows=>rows.size))throw Error("Process3d unowned or alternate-variant row")}
}
/** 📥️ Reconstruct the actual canonical owner from all explicit relational fields. */
export async function process3dSnapshotFromSqliteDatabase(database:SqliteDatabase,options:ArtifactSqliteOptions={}):Promise<Process3dSnapshot>{
 const rows=await Rows.create(database,options),doc=rows.one(0,0n)!,stock=rows.one(2,doc.rowid)!;const stockPayload={id:t(stock,2),label:t(stock,3),material:optional(stock,4),pose:pose(rows.one(3,stock.rowid)!),solid:rows.solid(i(rows.one(11,stock.rowid)!,2))};
 const readOperand=async(rule:bigint):Promise<Process3dRuleOperand[]>=>{
  const result:Process3dRuleOperand[]=[];
  for(const row of await rows.list(35,rule)){
   const kind=t(row,3),name=t(row,4);
   if(kind==="constant"){if(name!=="")throw Error("Process3d constant operand name differs");result.push({operand:kind,value:f(rows.one(36,row.rowid)!,2,36)})}
   else if(kind==="parameter")result.push({operand:kind,id:name});
   else if(kind==="stock"&&["width","depth","height","maxDimension","minDimension"].includes(name))result.push({operand:kind,quantity:name as StockQuantity});
   else if(kind==="placement"&&name==="edgeDistance")result.push({operand:kind,quantity:name});
   else throw Error("Process3d rule operand differs");
  }
  if(result.length!==2)throw Error("Process3d rule operand cardinality differs");return result;
 };
 const machines=[];for(const m of await rows.list(12,doc.rowid)){
  const capabilities=[];for(const c of await rows.list(13,m.rowid)){
   const parameters=[];for(const p of await rows.list(20,c.rowid))parameters.push({id:t(p,3),label:{en:t(p,4),de:t(p,5)},value:f(p,6,20),unit:t(p,7),min:f(p,8,20),max:f(p,9,20),step:f(p,10,20)});
   const rules=[];for(const r of await rows.list(21,c.rowid)){const operands=await readOperand(r.rowid);rules.push({id:t(r,3),comparison:t(r,4),severity:t(r,5),factor:f(r,6,21),margin:f(r,7,21),message:{en:t(r,8),de:t(r,9)},left:operands[0],right:operands[1]})}
   capabilities.push({id:t(c,3),label:{en:t(c,4),de:t(c,5)},description:{en:t(c,6),de:t(c,7)},iconId:t(c,8),recipe:rows.recipe(c.rowid,t(c,9)),duration:{setupSeconds:f(c,10,13),secondsPerCubicMeter:f(c,11,13)},parameters,rules})
  }
  machines.push({id:t(m,3),label:{en:t(m,4),de:t(m,5)},description:{en:t(m,6),de:t(m,7)},iconId:t(m,8),catalogId:optional(m,9),capabilities})
 }
 const stepPayloads:Process3dStep[]=[];for(const step of await rows.list(22,doc.rowid)){const origin=rows.one(23,step.rowid,false),m=rows.one(24,step.rowid)!,measure=await rows.measure(m.rowid,t(m,2));const enabled=i(step,6);if(enabled!==0n&&enabled!==1n)throw Error("Process3d boolean differs");stepPayloads.push({id:t(step,3),label:t(step,4),input:t(step,5),enabled:enabled===1n,origin:origin?{machineId:t(origin,2),capabilityId:t(origin,3)}:undefined,measure})}
 const toolSolids=[];for(const row of await rows.list(31,doc.rowid))toolSolids.push(child(row,3));const result=parseProcess3dSnapshot({workshop:{machines},stockId:t(doc,1),stockLabel:t(doc,2),stockPose:pose(rows.one(1,doc.rowid)!),stockPayload,stockSolid:child(rows.one(29,doc.rowid)!,2),steps:child(rows.one(30,doc.rowid)!,2),stepPayloads,toolSolids});rows.finish();await artifactSqliteCheckpoint(options,"reconstructSnapshot",1,1);return result
}
