/** 🧩 One shaped owner of the compute result (`shapeComputeResultV1`, `🕰️generations/🔌️load/🟨️.mjs`): the owner of a part read with its edges, its target names and the node. `edges` are the ordered edges of the owner. */
const common=(owner,edges,kind)=>({name:owner.name,root:owner.root,kind,edges,...(owner.config?{config:owner.config}:{}),...(owner.nativeRoot?{nativeRoot:owner.nativeRoot}:{}),...(owner.tag?{tag:owner.tag}:{}),...(owner.reads?{reads:owner.reads}:{})});

/** 🧱 The current construction, verbatim in meaning: `node` is read from the part owner twice (the node, then its targets) and the shaped owner holds the node. */
export function shapedOwnerEagerV1(owner,edges){
 const kind=owner.unavailable?"unavailable":"project";
 return{name:owner.name,root:owner.root,kind,node:owner.unavailable??owner.node,edges,targets:owner.unavailable?[]:Object.keys(owner.node?.targets??{}),...(owner.config?{config:owner.config}:{}),...(owner.nativeRoot?{nativeRoot:owner.nativeRoot}:{}),...(owner.tag?{tag:owner.tag}:{}),...(owner.reads?{reads:owner.reads}:{})};
}

/** 🌊 The streamed construction: the target names come from the owner without reading its node (`targetNames` of a lazy entry, else from the node once), and `node` is an accessor that delegates to the part owner, so the shaped owner holds no node: whoever stores the owner reads `node` once, when it is its turn. An unavailable owner keeps its small value. Key order, enumerability and values equal the eager owner. */
export function shapedOwnerLazyV1(owner,edges){
 const kind=owner.unavailable?"unavailable":"project",targets=owner.unavailable?[]:owner.targetNames??Object.keys(owner.node?.targets??{});
 const shaped={name:owner.name,root:owner.root,kind};
 if(owner.unavailable)shaped.node=owner.unavailable;else Object.defineProperty(shaped,"node",{enumerable:true,configurable:true,get:()=>owner.node});
 shaped.edges=edges;shaped.targets=targets;
 for(const[key,value]of Object.entries(common(owner,edges,kind)))if(!(key in shaped))shaped[key]=value;
 return shaped;
}
