/** 📏️ Document-axis alignment and equal edge spacing, preserving input order. */
export function arrange(bounds:readonly (readonly number[])[],operation:string):[number,number][]|null {
  if(!["alignLeft","alignCenter","alignRight","alignTop","alignMiddle","alignBottom","distributeHorizontal","distributeVertical"].includes(operation)) return null;
  const distributing=operation.startsWith("distribute"),horizontal=["alignLeft","alignCenter","alignRight","distributeHorizontal"].includes(operation),axis=horizontal?0:1;
  if(bounds.length<(distributing?3:2) || bounds.some(b=>b.length!==4 || !b.every(Number.isFinite) || b[2]!<0 || b[3]!<0 || !Number.isFinite(b[axis]!+b[axis+2]!))) return null;
  const order=bounds.map((_,i)=>i),starts=bounds.map(b=>b[axis]!),sizes=bounds.map(b=>b[axis+2]!);
  const min=starts.reduce((a,b)=>Math.min(a,b),Infinity),max=bounds.reduce((a,b)=>Math.max(a,b[axis]!+b[axis+2]!),-Infinity);
  if(distributing) order.sort((a,b)=>starts[a]!-starts[b]!);
  const gap=(max-min-sizes.reduce((a,b)=>a+b,0))/(bounds.length-1),result=bounds.map(()=>[0,0] as [number,number]);
  let cursor=min;
  for(const index of order) {
    const destination=distributing?cursor:["alignCenter","alignMiddle"].includes(operation)?min/2+max/2-sizes[index]!/2:["alignRight","alignBottom"].includes(operation)?max-sizes[index]!:min;
    result[index]![axis]=destination-starts[index]!;
    if(distributing) cursor+=sizes[index]!+gap;
  }
  return result.every(delta=>delta.every(Number.isFinite))?result:null;
}

/** 🎯️ Moves every box to the edge of `target`, or spreads them across it. */
export function arrangeWithin(bounds:readonly (readonly number[])[],target:readonly number[],operation:string):[number,number][]|null {
  if(bounds.length===0 || ![...target,...bounds.flat()].every(Number.isFinite)) return null;
  const [x,y,width,height]=target as [number,number,number,number];
  if(operation==="distributeHorizontal" || operation==="distributeVertical") {
    if(bounds.length<2) return null;
    const axis=operation==="distributeVertical"?1:0;
    return placed(bounds,axis,(target[axis+2]!-bounds.reduce((sum,b)=>sum+b[axis+2]!,0))/(bounds.length-1),target[axis]!);
  }
  const move:Record<string,(b:readonly number[])=>[number,number]>={
    alignLeft:(b)=>[x-b[0]!,0],alignCenter:(b)=>[x+width/2-b[0]!-b[2]!/2,0],alignRight:(b)=>[x+width-b[0]!-b[2]!,0],
    alignTop:(b)=>[0,y-b[1]!],alignMiddle:(b)=>[0,y+height/2-b[1]!-b[3]!/2],alignBottom:(b)=>[0,y+height-b[1]!-b[3]!],
  };
  return move[operation]?bounds.map(move[operation]):null;
}

/** ↔️ Leaves exactly `gap` between neighbouring boxes while the box at `anchor` stays. */
export function space(bounds:readonly (readonly number[])[],operation:string,gap:number,anchor:number):[number,number][]|null {
  const axis=operation==="spaceHorizontal"?0:operation==="spaceVertical"?1:null;
  if(axis===null || bounds.length<2 || !(anchor>=0 && anchor<bounds.length) || !Number.isFinite(gap) || !bounds.flat().every(Number.isFinite)) return null;
  const result=placed(bounds,axis,gap,0),shift=result[anchor]![axis]!;
  for(const delta of result) delta[axis]!-=shift;
  return result;
}

function placed(bounds:readonly (readonly number[])[],axis:number,gap:number,start:number):[number,number][] {
  const order=bounds.map((_,index)=>index).sort((a,b)=>bounds[a]![axis]!-bounds[b]![axis]!);
  const result=bounds.map(()=>[0,0] as [number,number]);
  let cursor=start;
  for(const index of order) { result[index]![axis]=cursor-bounds[index]![axis]!; cursor+=bounds[index]![axis+2]!+gap; }
  return result;
}
