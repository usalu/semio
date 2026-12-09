import{streamNeutralOwnersV1,assembleOwnersEagerV1}from"./stream.mjs";

/** 🪶 What the edge discovery and the metadata producer read of a project node: its name, root, `metadata.nativeRoot` and `metadata.semio`, and the names of its targets (a target is only asked for, never read). The light record of a node carries exactly that, so the consumers run on the light index while the nodes themselves stay in the spill. */
export const lightOwnerV1=node=>({name:node.name,root:node.root,...node.projectType===undefined?{}:{projectType:node.projectType},...node.metadata===undefined?{}:{metadata:{...node.metadata.nativeRoot===undefined?{}:{nativeRoot:node.metadata.nativeRoot},...node.metadata.semio===undefined?{}:{semio:node.metadata.semio}}},targets:Object.fromEntries(Object.keys(node.targets??{}).map(target=>[target,{}]))});

/** 🧷 The metadata of one owner folded into its node, exactly as the eager tail does it: the value must be an object with an object `metadata`, `semio` is merged field by field. */
export const withMetadataV1=(project,value)=>{
 if(!value||typeof value!=="object"||!("metadata"in value)||!value.metadata||typeof value.metadata!=="object"||Array.isArray(value.metadata))throw Error("Project metadata DATA object required");
 return{...project,metadata:{...project.metadata,...value.metadata,semio:{...project.metadata?.semio,...("semio"in value.metadata&&value.metadata.semio&&typeof value.metadata.semio==="object"?value.metadata.semio:{})}}};
};

/** 🧱 The current tail: metadata folded into every node in place, then the neutral copy of all of them. */
export function assembleTailEagerV1(projects,metadata,neutralize){
 for(const[name,value]of Object.entries(metadata)){if(!projects[name])continue;projects[name]=withMetadataV1(projects[name],value);}
 return assembleOwnersEagerV1(projects,neutralize);
}

/** 🌊 The same tail as an async iterable of batches of `[name, neutralNode]`: one node at a time is read from the spill (`read`), its metadata (when `metadata` holds an entry for it) is folded in, the entry is deleted from `metadata` so the clone of its module facts is released as the stream passes it, then it is neutralized and batched. The metadata of a name that has no node is validated as in the eager tail and ignored. */
export async function* streamTailV1({names,read,metadata,neutralize,estimate,budgetBytes,signal}){
 const known=new Set(names);
 for(const[name,value]of Object.entries(metadata))if(!known.has(name))delete metadata[name];
 yield*streamNeutralOwnersV1({names,read:name=>{const project=read(name),value=metadata[name];if(value===undefined)return project;delete metadata[name];return withMetadataV1(project,value);},neutralize,estimate,budgetBytes,signal});
}
