import {isDeepStrictEqual} from 'node:util';

const record=(value:unknown):value is Record<string,unknown>=>typeof value==='object'&&value!==null&&!Array.isArray(value);

/** 🔁️ Checks complete exported documents around one selected rule's reversible swap. */
export function grid2dSwapProof(input:Readonly<{before:unknown;after:unknown;reopened:unknown;restored:unknown;ruleId:string}>):boolean{
 const {before,after,reopened,restored,ruleId}=input;
 if(!record(before)||before.schema!=='s.wfc.grid2d'||!ruleId||!Array.isArray(before.tiles)||!Array.isArray(before.rules))return false;
 if(!before.tiles.every(row=>record(row)&&typeof row.id==='string'&&row.id.length>0)||!before.rules.every(record))return false;
 const tileIds=before.tiles.map(row=>(row as Record<string,unknown>).id as string);
 if(new Set(tileIds).size!==tileIds.length)return false;
 const matches=before.rules.filter(row=>row.id===ruleId);
 if(matches.length!==1)return false;
 const rule=matches[0]!;
 if(typeof rule.tileAId!=='string'||typeof rule.tileBId!=='string'||rule.tileAId===rule.tileBId||!tileIds.includes(rule.tileAId)||!tileIds.includes(rule.tileBId)||typeof rule.direction!=='string'||!rule.direction||typeof rule.allowed!=='boolean')return false;
 if(before.rules.some(row=>row!==rule&&row.tileAId===rule.tileBId&&row.tileBId===rule.tileAId&&row.direction===rule.direction))return false;
 const expected={...before,rules:before.rules.map(row=>row===rule?{...row,tileAId:rule.tileBId,tileBId:rule.tileAId}:row)};
 return isDeepStrictEqual(after,expected)&&isDeepStrictEqual(reopened,after)&&isDeepStrictEqual(restored,before);
}
