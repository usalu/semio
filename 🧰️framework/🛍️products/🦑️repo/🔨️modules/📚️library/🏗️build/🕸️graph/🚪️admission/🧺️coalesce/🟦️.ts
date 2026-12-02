import {buildGraphScopeKeyV1,readBuildGraphSelectionV1,type BuildGraphSelectionV1} from "../🟦️.ts";

/** 🧺️ Merges dependency-following task selections within the bound; owner-only selections share only an identical selection.
 * @see ../🧺️coalesce/🧪️tests/🟦️.ts */
export function coalesceBuildGraphSelectionsV1(current:BuildGraphSelectionV1,added:BuildGraphSelectionV1,maximumTasks:number):BuildGraphSelectionV1|undefined{
 if(current.kind!=="tasks"||added.kind!=="tasks"||(current.excludeDependencies===true)!==(added.excludeDependencies===true))return undefined;
 if(current.excludeDependencies===true&&buildGraphScopeKeyV1(current)!==buildGraphScopeKeyV1(added))return undefined;
 const tasks=new Map([...current.tasks,...added.tasks].map(task=>[JSON.stringify(task),task]));
 if(tasks.size>maximumTasks)return undefined;
 return readBuildGraphSelectionV1({kind:"tasks",tasks:[...tasks.values()],...current.excludeDependencies===true?{excludeDependencies:true}:{}});
}

/** 🛡️ Whether a read serves another: owner-only selections require exact identity, while dependency-following task selections may cover subsets; other selections cover only themselves.
 * @see ../🧺️coalesce/🧪️tests/🟦️.ts */
export function buildGraphSelectionCoversV1(group:BuildGraphSelectionV1,one:BuildGraphSelectionV1):boolean{
 if(group.kind!=="tasks"||one.kind!=="tasks")return buildGraphScopeKeyV1(group)===buildGraphScopeKeyV1(one);
 if(group.excludeDependencies===true||one.excludeDependencies===true)return buildGraphScopeKeyV1(group)===buildGraphScopeKeyV1(one);
 const listed=new Set(group.tasks.map(task=>JSON.stringify(task)));
 return one.tasks.every(task=>listed.has(JSON.stringify(task)));
}
