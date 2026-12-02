/** 🖼️ Independent deck geometry and image decoder check. */
(async () => {
const fs = require('node:fs/promises');
const path = require('node:path');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const { createRequire } = require('node:module');
const root = path.resolve(__dirname, '../../../../../../..');
const sharp = createRequire(path.join(root, 'package.json'))('sharp');
const subset = path.join(root, '✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any');
const imagePath = path.join(root, '🧰️framework/🔨️modules/🖼️assets/🖼️images/🏙️architecture/🏘️habitat-67.png');
const deck = await fs.readFile(path.join(subset, '🖼️assets/🎬️demo/🗣️.dsl.semio'), 'utf8');
const data = JSON.parse(await fs.readFile(path.join(__dirname, '🗑️generated/animate-oracle.json'), 'utf8'));
const head = /schema=(\S+)\s+source=src=("[^"]+")\s+kind=(\S+)\s+source-aspect=([\d.]+)\s+frame\s*\{\s*x=([\d.]+)\s+y=([\d.]+)\s+width=([\d.]+)\s+height=([\d.]+)\s*\}/.exec(deck);
assert.ok(head);
const frame = a => Object.fromEntries(['x','y','width','height'].map((key,i) => [key, Number(a[i])]));
const tileRe = /\{\s*id=(\S+)\s+name=(\S+)\s+crop\s*\{\s*x=([\d.]+)\s+y=([\d.]+)\s+width=([\d.]+)\s+height=([\d.]+)\s*\}\s*\}/g;
const tiles = [...deck.matchAll(tileRe)].map(m => ({id:m[1],name:m[2],crop:frame(m.slice(3,7))}));
const base = {schema:head[1],source:{src:JSON.parse(head[2]),kind:head[3],sourceAspect:Number(head[4]),frame:frame(head.slice(5,9))},tiles};
assert.deepStrictEqual(data.base, base);
assert.equal(tiles.length,15);
const bytes = await fs.readFile(imagePath);
const meta = await sharp(bytes).metadata();
assert.equal(meta.format,'jpeg');
assert.equal(meta.width,2560); assert.equal(meta.height,1707);
assert.equal(meta.width / meta.height,base.source.sourceAspect);
const response = await fetch('http://127.0.0.1:6073/'+base.source.src.split('/').filter(Boolean).map(encodeURIComponent).join('/'));
assert.equal(response.status,200);
const served = Buffer.from(await response.arrayBuffer());
assert.equal(crypto.createHash('sha256').update(served).digest('hex'),crypto.createHash('sha256').update(bytes).digest('hex'));
const mutate = (kind,p,input=base) => {
  const scene=structuredClone(input), index=id=>scene.tiles.findIndex(t=>t.id===id);
  switch(kind){
    case 'resize-source-frame': scene.source.frame=p.newFrame; break;
    case 'replace-source': scene.source=p.newSource; break;
    case 'create-tile': scene.tiles.splice(p.index,0,p.tile); break;
    case 'delete-tile': scene.tiles=scene.tiles.filter(t=>t.id!==p.id); break;
    case 'delete-tiles': scene.tiles=scene.tiles.filter(t=>!p.ids.includes(t.id)); break;
    case 'rename-tile': scene.tiles[index(p.id)].name=p.newName; break;
    case 'resize-tile-crop': scene.tiles[index(p.id)].crop=p.newCrop; break;
    case 'reorder-tiles': {const [tile]=scene.tiles.splice(index(p.id),1);scene.tiles.splice(Math.min(p.toIndex,scene.tiles.length),0,tile); break;}
    default: throw Error(kind);
  }
  return scene;
};
for(const r of data.results){assert.deepStrictEqual(r.after,mutate(r.kind,r.params));assert.deepStrictEqual(r.restored,base);}
let current = base;
for(const step of data.sequence){assert.deepStrictEqual(step.before,current);current=mutate(step.kind,step.params,current);assert.deepStrictEqual(step.after,current);}
for(const tile of tiles){
  const c=tile.crop;
  assert.ok(c.x>=0&&c.y>=0&&c.width>0&&c.height>0&&c.x+c.width<=1&&c.y+c.height<=1);
  const left=Math.floor(c.x*meta.width),top=Math.floor(c.y*meta.height);
  const width=Math.floor((c.x+c.width)*meta.width)-left,height=Math.floor((c.y+c.height)*meta.height)-top;
  const stats=await sharp(bytes).extract({left,top,width,height}).stats();
  assert.ok(stats.channels.length>=3);
}
process.stdout.write(JSON.stringify({format:meta.format,width:meta.width,height:meta.height,tiles:tiles.length,examples:data.results.length,sequence:data.sequence.length,sha256:crypto.createHash('sha256').update(bytes).digest('hex')})+'\n');
})().catch(error => { console.error(error); process.exitCode = 1; });
