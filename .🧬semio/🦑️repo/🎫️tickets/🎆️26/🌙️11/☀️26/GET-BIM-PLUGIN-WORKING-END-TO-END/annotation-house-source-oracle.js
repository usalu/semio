const fs = require("fs");
const root = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const model = JSON.parse(fs.readFileSync(root + "🖼️assets/🏡️house/📸️snapshot.json"));
const ifc = fs.readFileSync(root + "🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc", "utf8");
const rows = new Map([...ifc.matchAll(/^#(\d+)=(.*);$/gm)].map(m => [m[1], m[2]]));
const values = [];
for (const [id, tag] of Object.entries(model.tags)) {
  const wall = model.walls[tag.element];
  const opening = model.openings[tag.element];
  const space = model.spaces[tag.element];
  let label, x, y;
  if (wall) {
    const axis = wall.axis.Line;
    x = (axis.start.x + axis.end.x) / 2; y = (axis.start.y + axis.end.y) / 2;
    label = tag.category === "Name" ? wall.name : model.wall_types[wall.wall_type].name;
  } else if (space) {
    ({x, y} = space.boundary.Bounded.seed); label = space.number;
  } else if (opening) {
    const axis = model.walls[opening.host].axis.Line;
    const dx = axis.end.x - axis.start.x, dy = axis.end.y - axis.start.y, length = Math.hypot(dx, dy);
    x = axis.start.x + opening.offset * dx / length; y = axis.start.y + opening.offset * dy / length;
    const kind = model.door_types[opening.kind.Door.door_type], precision = model.annotation_styles[tag.style].precision;
    label = (opening.width ?? kind.width).toFixed(precision) + " × " + (opening.height ?? kind.height).toFixed(precision);
  } else throw Error("unsupported target " + id);
  values.push([id,label,x+tag.offset.x,y+tag.offset.y,model.annotation_styles[tag.style].text_height]);
}
for (const [id,n] of Object.entries(model.text_notes)) values.push([id,n.text,n.position.x,n.position.y,model.annotation_styles[n.style].text_height]);
for (const [id,label,x,y,height] of values) {
  const slash = String.fromCharCode(92); const encoded = label.replaceAll("×", slash + "X2" + slash + "00D7" + slash + "X0" + slash);
  const product = [...rows.values()].find(r => r.startsWith("IFCANNOTATION(") && r.includes("'" + id + "'"));
  if (!product || !product.includes("'" + encoded + "'")) throw Error("description " + id);
  const literalEntry = [...rows.entries()].find(([,r]) => r.startsWith("IFCTEXTLITERALWITHEXTENT('" + encoded + "',"));
  if (!literalEntry) throw Error("literal " + id);
  const lit = literalEntry[1].match(/,#(\d+),\.LEFT\.,#(\d+),'bottom-middle'\)$/);
  if (!lit) throw Error("literal refs " + id);
  const placement = rows.get(lit[1]).match(/^IFCAXIS2PLACEMENT2D\(#(\d+),#\d+\)$/);
  const point = rows.get(placement[1]).match(/^IFCCARTESIANPOINT\(\(([^,]+),([^\)]+)\)\)$/);
  const extent = rows.get(lit[2]).match(/^IFCPLANAREXTENT\(([^,]+),([^\)]+)\)$/);
  if (Math.abs(+point[1]-x)>1e-10 || Math.abs(+point[2]-y)>1e-10 || Math.abs(+extent[1]-[...label].length*height*0.55)>1e-10 || +extent[2]!==height) throw Error("geometry " + id);
}
console.log("Validated " + values.length + " authored tags and notes against the House IFC fixture.");
