const record = x => x !== null && typeof x === 'object' && !Array.isArray(x);
const strings = x => Array.isArray(x) && x.length > 0 && x.every(y => typeof y === 'string' && y.length > 0) && new Set(x).size === x.length;
export function compareOwnerSnapshots(before, after) {
  for (const x of [before, after]) {
    const g=x?.graph, b=x?.build;
    if (x?.schema !== 'semio.pdf.owner-snapshot/v1' || !record(g) || !record(b) || !record(g.variant) || !record(g.playground) || !record(g.descriptor) || !record(g.factory) || !Array.isArray(g.factory.receipts) || !record(g.authored) || !Array.isArray(g.authored.nativeCodecs) || !record(g.trusted) || !Array.isArray(g.trusted.nativeCodecs) || !Array.isArray(g.closure) || !g.closure.length || !strings(g.closure.map(v=>v?.pluginId)) || !strings(g.variant.apps) || !strings(x.orderedDescriptorAppIds) || typeof g.playground.app !== 'string' || !g.variant.apps.includes(g.playground.app) || !x.orderedDescriptorAppIds.includes(g.playground.app) || typeof b.manifestPath !== 'string' || b.manifestPath !== g.variant.manifest || !record(b.package) || typeof b.package.name !== 'string' || b.package.name !== g.variant.alternatePackage || !record(b.lib) || !record(b.features) || !record(b.dependencies) || !Array.isArray(b.owners) || b.owners.length !== g.closure.length || b.owners.some((owner,i)=>owner?.id !== g.closure[i].pluginId || typeof owner.root !== 'string' || !owner.root)) throw Error('invalid or incomplete PDF owner snapshot');
  }
  function diff(a,b,path='$') {
    if (Object.is(a,b)) return [];
    if (a && b && typeof a==='object' && typeof b==='object' && Array.isArray(a)===Array.isArray(b)) return [...new Set([...Object.keys(a),...Object.keys(b)])].sort().flatMap(k=>diff(a[k],b[k],path+'.'+k));
    return [{path,before:a??null,after:b??null}];
  }
  return diff(before,after);
}
