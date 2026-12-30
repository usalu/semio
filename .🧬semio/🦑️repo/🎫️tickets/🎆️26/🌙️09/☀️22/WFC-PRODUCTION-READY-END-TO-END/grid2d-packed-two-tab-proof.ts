import {isDeepStrictEqual} from 'node:util';
export type Snapshot = {tiles:readonly {id:string}[];pinned:readonly {x:number;y:number;tileId:string}[]};
export type Handover = {firstBefore:string;secondBefore:string;firstAfter:string;secondAfter:string;before:Snapshot;edited:Snapshot;reopened:Snapshot};
/** 🧾️ Require exclusive writer roles, one newly authored pinned tile and exact retained content. */
export function twoTabProof(c:Handover,tileId:string):boolean {
  const count=(s:Snapshot)=>s.tiles.filter(t=>t.id===tileId).length;
  return c.firstBefore==='editor' && c.secondBefore==='viewer' && c.firstAfter==='viewer' && c.secondAfter==='editor' && count(c.before)===0 && count(c.edited)===1 && c.edited.pinned.some(p=>p.x===0 && p.y===0 && p.tileId===tileId) && isDeepStrictEqual(c.edited,c.reopened);
}
