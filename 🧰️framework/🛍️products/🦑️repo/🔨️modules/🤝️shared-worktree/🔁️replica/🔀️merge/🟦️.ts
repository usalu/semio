import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📏️ Largest side in bytes the apply merges (8 MiB); a bigger file is never merged.
 * @see ./🧬️schema/🔣️.json */
export const mergeBytesLimitV1=schema.definitions.Limits.const.bytes;

/** ✂️ Most line edits between the base and one side that the merge aligns (4096); a side further away is not merged. */
export const mergeEditsLimitV1=schema.definitions.Limits.const.edits;

/** 🧾️ The answer of the three-way merge: the merged bytes, or why there are none. */
export type MergeOutcomeV1=Readonly<{clean:true;merged:Uint8Array}>|Readonly<{clean:false;reason:"binary"|"too-large"|"too-different"|"conflict"}>;

type Hunk=Readonly<{start:number;end:number;from:number;to:number}>;

const latin=(bytes:Uint8Array):string=>Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("latin1");

function linesOf(text:string):string[]{
 const lines:string[]=[];
 let start=0;
 for(let at=text.indexOf("\n");at!==-1;at=text.indexOf("\n",start)){lines.push(text.slice(start,at+1));start=at+1;}
 if(start<text.length)lines.push(text.slice(start));
 return lines;
}

function hunksOf(a:Int32Array,b:Int32Array,limit:number,distance?:{value:number}):Hunk[]|undefined{
 let prefix=0,suffix=0;
 while(prefix<a.length&&prefix<b.length&&a[prefix]===b[prefix])prefix++;
 while(suffix<a.length-prefix&&suffix<b.length-prefix&&a[a.length-1-suffix]===b[b.length-1-suffix])suffix++;
 const n=a.length-prefix-suffix,m=b.length-prefix-suffix,at=(x:number)=>a[prefix+x]!,bt=(y:number)=>b[prefix+y]!;
 if(n===0&&m===0){if(distance)distance.value=0;return [];}
 const max=n+m,offset=max+1,v=new Int32Array(2*max+3),trace:Int32Array[]=[];
 let found=-1;
 for(let d=0;d<=max&&d<=limit&&found<0;d++){
  for(let k=-d;k<=d;k+=2){
   let x=k===-d||(k!==d&&v[offset+k-1]!<v[offset+k+1]!)?v[offset+k+1]!:v[offset+k-1]!+1,y=x-k;
   while(x<n&&y<m&&at(x)===bt(y)){x++;y++;}
   v[offset+k]=x;
   if(x>=n&&y>=m){found=d;break;}
  }
  trace.push(v.slice(offset-d,offset+d+1));
 }
 if(found<0)return undefined;
 if(distance)distance.value=found;
 const match=new Int32Array(n).fill(-1);
 let x=n,y=m;
 for(let d=found;d>0;d--){
  const previous=trace[d-1]!,k=x-y,old=(key:number)=>previous[key+d-1]!,down=k===-d||(k!==d&&old(k-1)<old(k+1)),key=down?k+1:k-1,px=old(key),py=px-key,sx=down?px:px+1;
  for(let i=sx;i<x;i++)match[i]=py+(down?1:0)+(i-sx);
  x=px;y=py;
 }
 for(let i=0;i<x;i++)match[i]=i;
 const hunks:Hunk[]=[];
 let i=0,j=0;
 for(;;){
  const si=i,sj=j;
  while(i<n&&match[i]===-1)i++;
  const nj=i<n?match[i]!:m;
  if(i>si||nj>sj)hunks.push({start:prefix+si,end:prefix+i,from:prefix+sj,to:prefix+nj});
  if(i>=n)break;
  i++;j=nj+1;
 }
 return hunks;
}

/** 📏️ The number of edited lines (the length of the shortest edit script) between `from` and `to`, or `null` beyond `limit` edits: the diff of the merge costs this many rounds over the lines between the common head and tail, so a test measures the work and not the seconds. Twin of `edit_distance` in `🦀️.rs`. */
export function editDistanceV1(from:Uint8Array,to:Uint8Array,limit:number):number|null{
 const ids=new Map<string,number>(),intern=(lines:string[])=>Int32Array.from(lines,line=>{let id=ids.get(line);if(id===undefined){id=ids.size;ids.set(line,id);}return id;});
 const distance={value:0};
 return hunksOf(intern(linesOf(latin(from))),intern(linesOf(latin(to))),limit,distance)===undefined?null:distance.value;
}

/** 🔀️ Three-way merge of the lines of `ours` and `theirs` against their common `base`, byte exact (lines end at `\n`, the last one may lack it). Changes of the two sides that overlap or touch (no unchanged base line between them) are a conflict unless both sides made the same change; binary content (a NUL byte), sides over `mergeBytesLimitV1` and sides more than `mergeEditsLimitV1` line edits away from the base are never merged. Clean merges agree with `git merge-file`, which may still merge a few cases this merge calls a conflict. */
export function mergeTextV1(base:Uint8Array,ours:Uint8Array,theirs:Uint8Array):MergeOutcomeV1{
 if(Buffer.compare(ours,theirs)===0||Buffer.compare(base,theirs)===0)return {clean:true,merged:ours};
 if(Buffer.compare(base,ours)===0)return {clean:true,merged:theirs};
 if(base.byteLength>mergeBytesLimitV1||ours.byteLength>mergeBytesLimitV1||theirs.byteLength>mergeBytesLimitV1)return {clean:false,reason:"too-large"};
 if(base.includes(0)||ours.includes(0)||theirs.includes(0))return {clean:false,reason:"binary"};
 const ids=new Map<string,number>(),intern=(lines:string[])=>Int32Array.from(lines,line=>{let id=ids.get(line);if(id===undefined){id=ids.size;ids.set(line,id);}return id;});
 const [b,o,t]=[base,ours,theirs].map(bytes=>linesOf(latin(bytes))) as [string[],string[],string[]];
 const bi=intern(b),left=hunksOf(bi,intern(o),mergeEditsLimitV1),right=hunksOf(bi,intern(t),mergeEditsLimitV1);
 if(left===undefined||right===undefined)return {clean:false,reason:"too-different"};
 const all=[...left.map(hunk=>({hunk,side:0})),...right.map(hunk=>({hunk,side:1}))].sort((p,q)=>p.hunk.start-q.hunk.start||p.hunk.end-q.hunk.end||p.side-q.side),sides=[o,t],out:string[]=[];
 let cursor=0;
 for(let index=0;index<all.length;){
  const group=[all[index]!];
  let end=all[index]!.hunk.end;
  for(index++;index<all.length&&all[index]!.hunk.start<=end;index++){group.push(all[index]!);end=Math.max(end,all[index]!.hunk.end);}
  const start=group[0]!.hunk.start;
  for(let line=cursor;line<start;line++)out.push(b[line]!);
  const span=(side:number):string[]=>{const own=group.filter(member=>member.side===side).map(member=>member.hunk),first=own[0]!,last=own.at(-1)!;return sides[side]!.slice(first.from-(first.start-start),last.to+(end-last.end));};
  const touched=new Set(group.map(member=>member.side));
  if(touched.size===1)out.push(...span(group[0]!.side));
  else{
   const mine=span(0),yours=span(1);
   if(mine.length!==yours.length||mine.some((line,at)=>line!==yours[at]))return {clean:false,reason:"conflict"};
   out.push(...mine);
  }
  cursor=end;
 }
 for(let line=cursor;line<b.length;line++)out.push(b[line]!);
 return {clean:true,merged:Buffer.from(out.join(""),"latin1")};
}

const membership=schema.definitions.Membership.const;

type Entry=Readonly<{start:number;end:number;text:string}>;

function arrayEntries(text:string,open:number):{entries:Entry[];end:number}{
 const entries:Entry[]=[];
 let depth=0,at=open;
 for(;at<text.length;at++){
  const char=text[at]!;
  if(char==="#"){const stop=text.indexOf("\n",at);if(stop===-1)return {entries,end:text.length};at=stop;}
  else if(char==="\""||char==="'"){
   const start=at;
   for(at++;at<text.length&&text[at]!==char&&text[at]!=="\n";at++)if(char==="\""&&text[at]==="\\")at++;
   if(depth===1)entries.push({start,end:at+1,text:text.slice(start+1,at)});
  }
  else if(char==="[")depth++;
  else if(char==="]"&&--depth===0)return {entries,end:at+1};
 }
 return {entries,end:text.length};
}

function removal(text:string,entry:Entry):[number,number]{
 const lineStart=text.lastIndexOf("\n",entry.start-1)+1,skip=(at:number)=>{while(text[at]===" "||text[at]==="\t")at++;return at;},comma=text[skip(entry.end)]===",",tail=comma?skip(skip(entry.end)+1):skip(entry.end);
 let after=tail;
 if(text[after]==="#"){const stop=text.indexOf("\n",after);after=stop===-1?text.length:stop;}
 if(skip(lineStart)===entry.start&&(after>=text.length||text[after]==="\n"||text[after]==="\r"))return [lineStart,text[after]==="\r"?after+2:after+1];
 if(comma)return [entry.start,tail];
 let before=entry.start;
 while(text[before-1]===" "||text[before-1]==="\t")before--;
 if(text[before-1]===","){before--;while(text[before-1]===" "||text[before-1]==="\t")before--;}
 return [before,entry.end];
}

/** 🧭️ Drops from the `members` array of the `[workspace]` table every entry that its `exclude` array names too (exclusion wins), so that a peer adding a crate the local workspace excludes cannot put it back; the layout of every other byte, table and key stays. Run on the clean merge of a `Cargo.toml`. Twin of `reconcile_workspace_membership` in `🦀️.rs`.
 * @see ./🧬️schema/🔣️.json */
export function reconcileWorkspaceMembershipV1(bytes:Uint8Array):Uint8Array{
 const text=latin(bytes),members:Entry[]=[],excluded=new Set<string>();
 let inside=false;
 for(let line=0;line<text.length;){
  const stop=text.indexOf("\n",line),next=stop===-1?text.length:stop+1,row=text.slice(line,next),trimmed=row.trimStart();
  if(trimmed.startsWith("[")){inside=new RegExp(`^\\[\\s*${membership.table}\\s*\\]\\s*(#.*)?$`).test(trimmed.trimEnd());line=next;continue;}
  const key=/^([A-Za-z0-9_.-]+)\s*=\s*\[/.exec(trimmed);
  if(key===null){line=next;continue;}
  const {entries,end}=arrayEntries(text,line+row.length-trimmed.length+key[0].length-1);
  if(inside&&key[1]===membership.kept)members.push(...entries);
  else if(inside&&key[1]===membership.excluded)for(const entry of entries)excluded.add(entry.text);
  const rest=text.indexOf("\n",end);
  line=rest===-1?text.length:rest+1;
 }
 const drops=members.filter(entry=>excluded.has(entry.text));
 if(drops.length===0)return bytes;
 let out=text;
 for(const entry of drops.reverse()){const [from,to]=removal(out,entry);out=out.slice(0,from)+out.slice(to);}
 return Buffer.from(out,"latin1");
}
