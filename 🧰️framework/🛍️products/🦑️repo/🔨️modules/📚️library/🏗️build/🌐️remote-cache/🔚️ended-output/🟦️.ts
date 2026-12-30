import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {remoteCacheLoneErrorOutputV1} from "../🔬️action-result/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📜️ The authored bounds of dropping ended output.
 * @see ./🧬️schema/🔣️.json */
export const REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1:RemoteCacheEndedOutputRulesV1=schema.definitions.Policy.const;

/** 📏️ When a piece of live output is ended and how much one pass may look at. */
export type RemoteCacheEndedOutputRulesV1=Readonly<{idleMilliseconds:number;maximumPieceBytes:number;valuesPerPass:number;readWidth:number;passMilliseconds:number;rememberedKeys:number}>;

/** 🗃️ One action result as the judge sees it: `stamp` is the time its sidecar stored it (0 without one), `declared` that it said what it was built from, `referenced` that it names blobs. */
export type RemoteCacheEndedCandidateV1=Readonly<{key:string;size:number;accessed:number;stamp:number;declared:boolean;referenced:boolean}>;

/** 🔌️ What one pass reads through: the positions `0..extent-1` (`at` answers `undefined` for a position that holds no action result), the value of a key, the entries a claim or a write holds, the cooperative yield, the cancellation and, where the file budget of the machine is tighter, how many values are read at once. */
export type RemoteCacheEndedPassV1=Readonly<{extent:number;at(position:number):RemoteCacheEndedCandidateV1|undefined;read(key:string):Promise<Uint8Array|undefined>;now:number;guarded?:((key:string)=>boolean)|undefined;turn?:(()=>Promise<void>|undefined)|undefined;stopped?:(()=>boolean)|undefined;clock?:(()=>number)|undefined;width?:number|undefined}>;

const VALUE_OVERHEAD_BYTES=64;
const piece=compileJsonSchemaSubset({$ref:"#/definitions/Piece"},schema);

/** 🧻️ Whether the bytes of an action result are one piece of live output: nothing but an inline standard error that is exactly a `Piece`. */
export function remoteCacheEndedOutputPieceV1(value:Uint8Array,rules:RemoteCacheEndedOutputRulesV1=REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1):boolean{
 const output=remoteCacheLoneErrorOutputV1(value);
 if(output===undefined||output.length===0||output.length>rules.maximumPieceBytes)return false;
 try{return piece.validate(JSON.parse(new TextDecoder().decode(output))).length===0;}catch{return false;}
}

/** 🔚️ Finds the ended pieces of live output, a bounded pass at a time: it goes round the positions from where the last pass stopped, reads only small action results that declared nothing, reference nothing, are not guarded and were neither stored nor read for `idleMilliseconds`, and remembers a value that is no piece until it is stored again. Answers each piece with the last use it was judged at, so a removal can tell that it was read or replaced since.
 * @see ./🧬️schema/🔣️.json */
export class RemoteCacheEndedOutputV1{
 private readonly others=new Map<string,number>();
 private position=0;
 private readonly rules:RemoteCacheEndedOutputRulesV1;
 constructor(rules:RemoteCacheEndedOutputRulesV1=REMOTE_CACHE_ENDED_OUTPUT_POLICY_V1){this.rules=rules;}

 /** 🧠️ How many values it remembers as no piece. */
 get remembered():number{return this.others.size;}

 /** 🔎️ Runs one pass. */
 async judge(pass:RemoteCacheEndedPassV1):Promise<ReadonlyMap<string,number>>{
  const rules=this.rules,clock=pass.clock??Date.now,until=clock()+rules.passMilliseconds,width=Math.max(1,Math.min(rules.readWidth,pass.width??rules.readWidth)),ended=new Map<string,number>(),batch:RemoteCacheEndedCandidateV1[]=[],extent=pass.extent;
  let at=this.position<extent?this.position:0,read=0;
  const flush=async():Promise<void>=>{
   const rows=batch.splice(0),values=await Promise.all(rows.map(row=>pass.read(row.key)));
   rows.forEach((row,index)=>{const value=values[index];if(value===undefined)return;if(remoteCacheEndedOutputPieceV1(value,rules))ended.set(row.key,row.accessed);else this.remember(row.key,row.stamp);});
  };
  for(let seen=0;seen<extent&&read<rules.valuesPerPass;seen++){
   if(pass.stopped?.()===true||clock()>=until)break;
   await pass.turn?.();
   const row=pass.at(at);at=(at+1)%extent;
   if(row===undefined||row.declared||row.referenced||row.size>rules.maximumPieceBytes+VALUE_OVERHEAD_BYTES)continue;
   if(pass.now-Math.max(row.accessed,row.stamp)<rules.idleMilliseconds||pass.guarded?.(row.key)===true||this.others.get(row.key)===row.stamp)continue;
   batch.push(row);read++;
   if(batch.length>=width)await flush();
  }
  if(pass.stopped?.()!==true)await flush();
  this.position=at;
  return ended;
 }

 private remember(key:string,stamp:number):void{
  this.others.delete(key);this.others.set(key,stamp);
  for(const oldest of this.others.keys()){if(this.others.size<=this.rules.rememberedKeys)break;this.others.delete(oldest);}
 }
}
