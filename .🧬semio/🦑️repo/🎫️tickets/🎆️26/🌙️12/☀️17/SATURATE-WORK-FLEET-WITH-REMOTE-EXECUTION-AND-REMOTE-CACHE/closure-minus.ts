import{readFileSync,existsSync}from"node:fs";import{dirname,resolve,join}from"node:path";
const {sidecarImportsV1}=await import(process.env.CLOSURE_MODULE!);
const self=process.env.SIDECAR_MODULE!;
const role=process.argv[2]!,mod={scheduler:"🗓️scheduler",cache:"🗄️cache",agent:"👷️agent"}[role]!;
const skip=process.argv.slice(3);
const walk=(entries:string[],stat:string[])=>{const seen=new Set<string>(),stack=[...entries];while(stack.length){const p=stack.pop()!;if(seen.has(p)||p.includes("/🛰️sidecar/🚦️ready/")||p.includes("/🛰️sidecar/🤝️ready-drain/")||skip.some(s=>p.includes(s)))continue;let src="";try{src=readFileSync(p,"utf8");}catch{continue;}seen.add(p);if(!/\.(ts|tsx|mts|js|mjs)$/.test(p))continue;for(const r of sidecarImportsV1(src)){if(r.dynamic&&stat.includes(p))continue;const n=resolve(dirname(p),r.specifier);if(existsSync(n)&&!seen.has(n))stack.push(n);}}return seen;};
const a=walk([self,join(dirname(self),mod,"🟦️.ts")],[self]);
console.log(role,"minus",skip.join(","),a.size);
console.log([...a].filter(f=>/relaunchable|warden\/|host-capacity/.test(f)).map(f=>f.split("/🏗️build/")[1]??f).join("\n"));
