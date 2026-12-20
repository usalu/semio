import{readFileSync,existsSync}from"node:fs";import{dirname,resolve}from"node:path";
const mod=await import(process.env.SIDECAR_MODULE!);const{sidecarImportsV1}=await import(process.env.CLOSURE_MODULE!);
const role=process.argv[2] as never,needle=process.argv[3]!;
const {entries,staticOnly}=mod.remoteExecutionSidecarEntriesV1(role);
const inert:string[]=mod.sidecarInertFragmentsV1?.(role)??[];
const parent=new Map<string,string>(),seen=new Set<string>(),stack=[...entries];
while(stack.length){const p=stack.pop()!;if(seen.has(p))continue;if(inert.some(f=>p.includes(f)))continue;seen.add(p);let src="";try{src=readFileSync(p,"utf8");}catch{continue;}
 if(!/\.(ts|tsx|mts|js|mjs)$/.test(p))continue;
 for(const r of sidecarImportsV1(src)){if(r.dynamic&&staticOnly.includes(p))continue;const n=resolve(dirname(p),r.specifier);if(existsSync(n)&&!seen.has(n)){if(!parent.has(n))parent.set(n,p);stack.push(n);}}}
for(const f of seen)if(f.includes(needle)){let c=f;const chain=[c];while(parent.has(c)){c=parent.get(c)!;chain.push(c);}console.log(chain.map(x=>x.split("/🏗️build/")[1]??x).join("\n  <- "));console.log();}
