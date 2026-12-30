function replace(source: string, anchor: string | RegExp, value: string): string {
  const match=typeof anchor==="string"?source.includes(anchor):anchor.test(source);
  if (!match) throw Error("Scalar export proof anchor changed: " + anchor);
  return source.replace(anchor,value);
}

/** 🪶 Certify a retained scalar owner from the unchanged record structure and the active journal. */
export function sourceWithoutSnapshotCopy(input: string): string {
  let source = replace(input,"return matched === requested.size;","return matched === requested.size && (!expected || index === 4);");
  source = replace(source,`  if (!plan.addedIds?.size&&!plan.typedPropertySlots?.size) return plan;
  const snapshot = await history.readSnapshot({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });
  if(plan.typedPropertySlots?.size){`,`  if (plan.typedPropertySlots?.size) {`);
  source = replace(source,/^    const remaining=new Set\(plan\.typedPropertySlots\.keys\(\)\)[\s\S]*?^    if\(remaining\.size\)return;$/m,`    const before = new Map<bigint, Map<number, IfcValue>>();
    for (const slots of plan.typedPropertySlots.values()) {
      if (slots.size !== 1 || !slots.has(2)) return;
    }`);
  return replace(source,`  if(!plan.addedIds?.size)return history.revision===revision?plan:undefined;
  if (history.revision !== revision || plan.addedIds.size > snapshot.entities.length) return;`,`  if (history.revision !== revision) return;
  if (!plan.addedIds?.size) return plan;
  const snapshot = await history.readSnapshot({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });
  if (history.revision !== revision || plan.addedIds.size > snapshot.entities.length) return;`);
}
