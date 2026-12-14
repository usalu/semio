// 🪟️ Cross-check authored straight window and void against retained IFC captures.
import { strict as assert } from "node:assert";
import { dirname, join } from "node:path";
const root = dirname(import.meta.path);
const vectors = await Bun.file(join(root, "ifc-straight-window-void-history.vectors.json")).json();
const captures = (await Bun.file(join(root, "ground-bay-history.vectors.json")).json()).captures;
const snapshotFile = Bun.file("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json");
assert.equal(new Bun.CryptoHasher("sha256").update(await snapshotFile.arrayBuffer()).digest("hex"), "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b");
const snapshot = await snapshotFile.json();
for (const capture of captures) {
  const file = Bun.file(join(root, capture.path)), bytes = await file.arrayBuffer();
  assert.equal(new Bun.CryptoHasher("sha256").update(bytes).digest("hex"), capture.sha256);
  const rows = new Map((new TextDecoder().decode(bytes).match(/^#\d+=.*$/gm) ?? []).map(line => [Number(line.match(/^#(\d+)/)![1]), line]));
  for (const v of vectors.cases) {
    const o = snapshot.openings[v.id], wall = snapshot.walls[o.host];
    assert.equal(o.host, v.host); assert.equal(o.offset, v.offset);
    assert.ok(wall.axis.Line && wall.top.StoreyTop);
    const kind = v.type ? snapshot.window_types[o.kind.Window.window_type] : o.kind.Void;
    if (v.type) assert.equal(o.kind.Window.window_type, v.type);
    assert.equal(o.width ?? kind.width, v.width); assert.equal(o.height ?? kind.height, v.height); assert.equal(o.sill_override ?? kind.sill ?? 0, v.sill);
    const line = wall.axis.Line, dx = line.end.x-line.start.x, dy = line.end.y-line.start.y, length = Math.hypot(dx,dy);
    assert.deepEqual([line.start.x+dx/length*v.offset,line.start.y+dy/length*v.offset,v.sill],v.anchor);
    const point = rows.get(v.point)!; assert.match(point,/IFCCARTESIANPOINT/);
    const coords = point.match(/\(\(([^)]+)\)\)/)![1].split(",").map(Number); assert.deepEqual(coords,v.anchor);
    const profile = rows.get(v.profile)!; assert.ok(profile.endsWith(","+v.width+","+v.thickness+");"));
    assert.ok(rows.get(v.solid)!.endsWith(","+v.height+");"));
    assert.ok(rows.get(v.opening)!.includes("'"+v.id+"'")); assert.ok(rows.get(v.relation)!.endsWith(",#"+v.opening+");"));
    if(v.fill) assert.ok(rows.get(v.fill)!.includes("'"+v.id+"'"));
    else assert.ok(![...rows.values()].some(row => /IFCRELFILLSELEMENT/.test(row) && row.includes(",#"+v.opening+",")));
  }
  console.log(capture.path + ": two source/IFC cases passed");
}
