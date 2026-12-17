/** 🛟️ One file of a closure as the fallback sees it: its bytes (`sha256`, `base64`) and the resolved imports the capture recorded. */
export type LastProvenFileV1=Readonly<{path:string;sha256:string;base64:string;imports:Readonly<Record<string,string>>}>;
/** 🛟️ What a fallback decided: the consistent closure and the paths held back at their last proven bytes (a path new to the tree is left out of the closure). */
export type LastProvenResultV1<F extends LastProvenFileV1>=Readonly<{files:readonly F[];held:readonly string[]}>;

/** 🛟️ Lets continuous peer edits promote the rest of a tree: every file a check refused falls back to its bytes of the last proven snapshot (or leaves the closure when it is new) and the checks run again, until the closure validates. A file whose own proven bytes still fail is explained by what it imports, so the changed files it imports fall back as well; a file that imports a file that left the closure is refused like any other. The result is a fixed point: if file A needs the new bytes of file B, both are new or both are old. Answers `undefined` when no proven snapshot exists, no progress is possible or `limit` rounds did not settle it.
 * @param candidate the closure as captured
 * @param proven the closure of the last proven snapshot
 * @param rowsOf the checks: the paths (and anything else) they refuse for a closure, given the files that differ from the proven ones
 * @see ../🟦️.ts the promotion that calls this */
export function lastProvenFallbackV1<F extends LastProvenFileV1>(candidate:readonly F[],proven:readonly F[],rowsOf:(files:readonly F[],fresher:readonly F[])=>readonly Readonly<{path:string}>[],limit=64):LastProvenResultV1<F>|undefined{
 if(proven.length===0)return undefined;
 const before=new Map(proven.map(file=>[file.path,file])),all=new Map(candidate.map(file=>[file.path,file])),held=new Set<string>();
 const differs=(path:string)=>{const file=all.get(path);return file!==undefined&&before.get(path)?.sha256!==file.sha256;};
 const check=()=>{
  const files=candidate.flatMap(file=>held.has(file.path)?before.has(file.path)?[before.get(file.path)!]:[]:[file]),present=new Set(files.map(file=>file.path));
  const dangling=files.filter(file=>Object.values(file.imports).some(target=>!/^installed:(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+@[^\s]{1,64}$/u.test(target)&&!present.has(target))).map(file=>({path:file.path}));
  return{files,byPath:new Map(files.map(file=>[file.path,file])),rows:dangling.length>0?dangling:rowsOf(files,files.filter(file=>before.get(file.path)?.sha256!==file.sha256))};
 };
 for(let round=0;round<limit;round++){
  const{files,byPath,rows}=check();
  if(rows.length===0){
   for(const path of[...held].sort().reverse()){held.delete(path);if(check().rows.length>0)held.add(path);}
   return Object.freeze({files:check().files,held:Object.freeze([...held].sort())});
  }
  let grew=false;
  const hold=(path:string)=>{if(!held.has(path)&&differs(path)){held.add(path);grew=true;}};
  for(const{path}of rows){
   const file=byPath.get(path);
   if(file===undefined||before.get(path)?.sha256!==file.sha256)hold(path);
   if(grew)continue;
   for(const target of Object.values(file?.imports??{}))hold(target);
  }
  if(!grew)return undefined;
 }
 return undefined;
}
