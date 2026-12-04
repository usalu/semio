/** 🧾️ Requires the original retained activation roster and component custody. */
export function validateReseedEvidence(evidence, custody, installed) {
 const hash=/^[a-f0-9]{64}$/u;
 if (!Array.isArray(evidence?.compiled) || evidence.compiled.length !== 2 || !Array.isArray(evidence.activated) || evidence.activated.length !== 3) throw Error("Reseed activation has the wrong artifact roster");
 const compiled=new Map(evidence.compiled.map(row=>[row.pluginId,row])), activated=new Map(evidence.activated.map(row=>[row.pluginId,row.artifactSha256]));
 if(compiled.size!==2||activated.size!==3) throw Error("Reseed activation has duplicate artifacts");
 for(const id of ["space","stdio"]) {
  const row=compiled.get(id);
  if(!row||!hash.test(row.componentSha256)||!hash.test(row.artifactSha256)||!hash.test(row.descriptorSha256)||row.componentSha256!==custody[id]||row.artifactSha256!==activated.get(id)) throw Error("Reseed component custody differs for "+id);
 }
 for(const id of ["space","stdio","stdio-pdf"]) if(!hash.test(activated.get(id)??"")||activated.get(id)!==installed[id]) throw Error("Reseed installed artifact differs for "+id);
 return evidence.compiled;
}
