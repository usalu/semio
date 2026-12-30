import assert from "node:assert/strict";
export function fitVisibleGrid(source:string):string {
 for(const [before,after] of [
  [
    "function referenceAxesAvailable(owner:Model):boolean {",
    "function axisProductVisible(owner: Model, id: string): boolean {\n  return !owner.visibility?.hidden.has(id) && (!owner.isolation || owner.isolation.id === id);\n}\n\nfunction referenceAxesAvailable(owner:Model):boolean {"
  ],
  [
    "!owner.visibility?.hidden.has(id) && (!owner.isolation || owner.isolation.id === id)) return true;",
    "axisProductVisible(owner, id)) return true;"
  ],
  [
    "if(current.visibility?.hidden.has(id)||current.isolation&&current.isolation.id!==id)continue;",
    "if(!axisProductVisible(current,id))continue;"
  ],
  [
    "  const framing=view.work>0&&view.meshes.length?view:activeAxis(current)?.framing;",
    "  const axes = activeAxis(current), framing = view.work > 0 && view.meshes.length ? view : axes?.framing;"
  ],
  [
    "  const {min,max}=framing.bounds;\n  if(![...min,...max]",
    "  const min: Point = [...framing.bounds.min], max: Point = [...framing.bounds.max];\n  if (axes && framing === view) {\n    for (const [id, grid] of axes.gridBounds) {\n      if (!axisProductVisible(current, id)) continue;\n      for (const dimension of [0, 1, 2] as const) {\n        min[dimension] = Math.min(min[dimension], grid.min[dimension]);\n        max[dimension] = Math.max(max[dimension], grid.max[dimension]);\n      }\n    }\n  }\n  if(![...min,...max]"
  ],
  [
    "  const next=focusPreviewBounds(framing,camera,framing.bounds,width,height);",
    "  const next=focusPreviewBounds(framing,camera,{min,max},width,height);"
  ]
]){
  assert.equal(source.split(before!).length,2,before);
  source=source.replace(before!,()=>after!);
 }
 return source;
}
