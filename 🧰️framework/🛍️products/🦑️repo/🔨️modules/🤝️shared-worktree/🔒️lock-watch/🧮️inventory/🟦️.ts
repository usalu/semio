/** 🧮️ Which files each workspace's answer came from and how they looked, so a round reads only what a change reaches. A path that ends in `/` stands for the names in a directory, which a member glob reads.
 * @see ../🧬️schema/🔣️.json */

/** 🔖️ Size, modification time and sum of one path; `null` for a path that was looked for and is not there. */
export type LockStampV1=readonly [number,number,string]|null;
/** 🗂️ The stamps of every path read, the paths each workspace reaches and when everything was last read. */
export type LockInventoryV1={fullMs:number;files:Record<string,LockStampV1>;reach:Record<string,readonly string[]>};
export type LockStatsV1=Readonly<{stat(path:string):Readonly<{size:number;mtimeMs:number}>|undefined;sum(path:string):string|undefined}>;

export const lockInventoryV1=():LockInventoryV1=>({fullMs:0,files:{},reach:{}});

/** 🔎️ The paths whose content differs: size and time are compared first, the sum only when they moved. */
export function lockChangedV1(inventory:LockInventoryV1,stats:LockStatsV1):ReadonlySet<string>{
 const changed=new Set<string>();
 for(const[path,old]of Object.entries(inventory.files)){
  const now=stats.stat(path);
  if(!now&&old===null||now&&old&&now.size===old[0]&&now.mtimeMs===old[1])continue;
  const sum=now?stats.sum(path):undefined;
  if(sum!==old?.[2])changed.add(path);
 }
 return changed;
}

/** 🕸️ The workspaces a change reaches: the new ones and those whose answer came from a changed path. */
export const lockAffectedV1=(inventory:LockInventoryV1,folders:readonly string[],changed:ReadonlySet<string>):readonly string[]=>folders.filter(folder=>inventory.reach[folder]?.some(path=>changed.has(path))??true);

/** 🖋️ Notes what `folder` reaches now. A path written since the round began gets no sum, so the next round looks at it again. */
export function lockNoteV1(inventory:LockInventoryV1,folder:string,reach:readonly string[],stats:LockStatsV1,began:number,noted:Set<string>):void{
 inventory.reach[folder]=reach;
 for(const path of reach){
  if(noted.has(path))continue;
  noted.add(path);
  const now=stats.stat(path);
  inventory.files[path]=!now?null:now.mtimeMs>=began?[-1,-1,""]:[now.size,now.mtimeMs,stats.sum(path)??""];
 }
}

/** 🧹️ Drops the workspaces that are gone and the paths nothing reaches any more. */
export function lockPruneV1(inventory:LockInventoryV1,folders:readonly string[]):void{
 const known=new Set(folders);
 for(const folder of Object.keys(inventory.reach))if(!known.has(folder))delete inventory.reach[folder];
 const used=new Set(Object.values(inventory.reach).flat());
 for(const path of Object.keys(inventory.files))if(!used.has(path))delete inventory.files[path];
}
