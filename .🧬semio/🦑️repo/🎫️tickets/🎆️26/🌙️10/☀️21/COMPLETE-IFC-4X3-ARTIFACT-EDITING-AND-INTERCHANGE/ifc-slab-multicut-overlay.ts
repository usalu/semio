export function applySlabMulticut(source:string,admission:string):string {
 const replace=(anchor:string,value:string)=>{if(source.split(anchor).length!==2)throw Error(`slab multicut seam changed: ${anchor}`);source=source.replace(anchor,value);};
 replace("  nativeDepth: number;","  nativeDepth: number;\n  existingCuts: { x:number; y:number; length:number; width:number }[];");
 replace("  for (const row of voids) {","  const hostVoids: IfcEntity[] = [];\n  for (const row of voids) {");
 replace('    if (host === hostId) throw Error("slab-cut.void");','    if (host === hostId) hostVoids.push(row);');
 replace("  let values = 0;",admission.trimEnd()+"\n  let values = 0;");
 replace("    nativeDepth: d\n", "    nativeDepth: d,\n    existingCuts\n");
 replace('  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];',`  for (const cut of t.existingCuts) {
    const gap = 16 * Number.EPSILON * Math.max(1, Math.abs(sx), Math.abs(sy), Math.abs(cut.x), Math.abs(cut.y), sl, sw, cut.length, cut.width);
    if (!(sx + sl/2 + gap < cut.x - cut.length/2
      || cut.x + cut.length/2 + gap < sx - sl/2
      || sy + sw/2 + gap < cut.y - cut.width/2
      || cut.y + cut.width/2 + gap < sy - sw/2)) throw Error("slab-cut.overlap");
  }
  const added: NonNullable<NonNullable<IfcDiff["entities"]>["added"]> = [];`);
 return source;
}
