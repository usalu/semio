/** 🔗️ What one module of the source closure leads to, read once per role and shared by every target of an owner: reading, parsing and resolving a module depends on the module and its role alone, so a walk per target only replays the edges. Without it an owner whose targets all match the whole repository read every module once per target (28 targets × 22 058 modules).
 * @see ../🟨️.mjs */
export function createSharedModuleEdgesV1(read){
 const known=new Map();
 return Object.freeze({
  async of(file,role){
   const key=role+"\0"+file;let edges=known.get(key);
   if(edges===undefined)known.set(key,edges=await read(file,role));
   return edges;
  },
  reads:()=>known.size,
 });
}
