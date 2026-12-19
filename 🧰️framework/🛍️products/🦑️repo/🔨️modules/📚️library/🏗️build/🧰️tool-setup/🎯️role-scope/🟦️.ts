import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ The authored scope of tool setup: the groups of the tool table and the groups every role needs. @see ./🧬️schema/🔣️.json */
export const TOOL_SCOPE_POLICY_V1=schema.definitions.Policy.const;
const texts=schema.definitions.Texts.const;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));

/** 🎭️ The roles a machine plays that the setup knows. */
export const TOOL_ROLES_V1:readonly string[]=Object.freeze(Object.keys(TOOL_SCOPE_POLICY_V1.roles));
/** 📋️ The part of the tool table the scope needs: the order of `groups.all` and the platforms of each tool. */
export type ToolScopeTableV1=Readonly<{groups:Readonly<{all:readonly string[]}>;tools:readonly Readonly<{id:string;platforms?:readonly string[]}>[]}>;

/** 🔎️ Whether a name is a role of the scope. */
export const isToolRoleV1=(name:string):boolean=>Object.hasOwn(TOOL_SCOPE_POLICY_V1.roles,name);

/** 🧮️ The ids of the tools a role sets up on a platform, in the order of the table: the members of its groups, without the tools the platform does not provide. A pure function of the table. */
export function toolIdsForRoleV1(role:string,platform:string,table:ToolScopeTableV1):readonly string[]{
 if(!isToolRoleV1(role))throw new Error(fill(texts.usage.en,{roles:TOOL_ROLES_V1.join("|"),got:role})+" / "+fill(texts.usage.de,{roles:TOOL_ROLES_V1.join("|"),got:role}));
 const wanted=new Set((TOOL_SCOPE_POLICY_V1.roles as Readonly<Record<string,readonly string[]>>)[role]!.flatMap(group=>(TOOL_SCOPE_POLICY_V1.groups as Readonly<Record<string,readonly string[]>>)[group]!));
 return Object.freeze(table.groups.all.filter(id=>wanted.has(id)&&(table.tools.find(row=>row.id===id)?.platforms===undefined||table.tools.find(row=>row.id===id)!.platforms!.includes(platform))));
}

/** 🚫️ The ids of the table a role leaves out on a platform, so the setup can say what it skipped. A pure function of the table. */
export function toolIdsOutsideRoleV1(role:string,platform:string,table:ToolScopeTableV1):readonly string[]{
 const selected=new Set(toolIdsForRoleV1(role,platform,table));
 return Object.freeze(table.groups.all.filter(id=>!selected.has(id)&&(table.tools.find(row=>row.id===id)?.platforms===undefined||table.tools.find(row=>row.id===id)!.platforms!.includes(platform))));
}

/** 🔤️ The arguments of the stage `tools` for a role: the declared arguments and the role; no role leaves them as declared. A pure function. */
export const toolsStageArgumentsV1=(declared:readonly string[],role:string|undefined):readonly string[]=>role===undefined?declared:[...declared,role];

/** 🛂️ Admits the setup-all command and its optional authored role. */
export function isToolsSetupAllV1(args:readonly string[]):boolean{
 return args[0]==="tools"&&args[1]==="setup"&&args[2]==="all"&&(args.length===3||args.length===4&&isToolRoleV1(args[3]!));
}

/** 🪢️ Admits the dependency commands that demand the case-sensitive Darwin compiler lane and may birth it. @see ./🧬️schema/🔣️.json */
export function isCompilerLaneDemandV1(args:readonly string[]):boolean{
 const demand=schema.definitions.CompilerLaneDemand.const;
 return demand.commands.some(row=>args[0]===row.command&&(!("modes"in row)||(row.modes as readonly string[]).includes(args[1]!)));
}

/** 🌱️ Selects the original commands authorized to prepare the dedicated Rust partition. */
export function isRustPartitionSetupV1(args:readonly string[]):boolean{
 const exact=schema.definitions.RustPartitionSetup.const;
 return isToolsSetupAllV1(args)||args.length===exact.length&&exact.every((value,index)=>args[index]===value);
}

/** 🧭️ Reads the arguments of `repo tools setup all`: no more than an optional known role, otherwise a refusal in both languages. */
export function parseToolsSetupAllV1(args:readonly string[]):Readonly<{role?:string}>{
 const rest=args.slice(3),roles=TOOL_ROLES_V1.join("|");
 if(!isToolsSetupAllV1(args))throw new Error(fill(texts.usage.en,{roles,got:args.join(" ")})+" / "+fill(texts.usage.de,{roles,got:args.join(" ")}));
 return rest.length===0?{}:{role:rest[0]!};
}

/** 🗣️ The line that says which tools a role leaves out, in both languages. */
export const toolScopeSkippedLinesV1=(role:string,skipped:readonly string[]):readonly string[]=>skipped.length===0?[]:(["en","de"] as const).map(language=>fill(texts.skipped[language],{role,count:skipped.length,tools:skipped.join(", ")}));

/** 🏗️ The build backends a role sets up: every backend, except the ones whose own tool row the role leaves out (the Bazel backend on a worker). A pure function of the table. */
export const toolBackendsForRoleV1=(backends:readonly string[],role:string|undefined,platform:string,table:ToolScopeTableV1):readonly string[]=>{
 const outside=role===undefined?[]:toolIdsOutsideRoleV1(role,platform,table);
 return Object.freeze(backends.filter(id=>!outside.includes(id)));
};
