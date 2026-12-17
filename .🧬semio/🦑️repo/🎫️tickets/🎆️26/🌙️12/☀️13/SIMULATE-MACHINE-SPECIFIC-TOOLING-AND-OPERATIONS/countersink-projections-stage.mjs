import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const edits = new Map();
async function replace(path, before, after) {
  const text = edits.has(path) ? edits.get(path) : await readFile(path, "utf8");
  if (!text.includes(before) || text.indexOf(before) !== text.lastIndexOf(before)) throw Error(`anchor differs: ${path}`);
  edits.set(path, text.replace(before, after));
}
for (const name of ["🔗️.graphql", "📸️snapshot/🔗️.graphql"]) {
  const path = root + name;
  await replace(path, "Process3dWorkingSolidCylinder | Process3dWorkingSolidSphere", "Process3dWorkingSolidCylinder | Process3dWorkingSolidFrustum | Process3dWorkingSolidSphere");
  await replace(path, "type Process3dWorkingSolidSphere {", "type Process3dWorkingSolidFrustum { kind: String! bottomRadius: Binary64Word! topRadius: Binary64Word! height: Binary64Word! }\ntype Process3dWorkingSolidSphere {");
  await replace(path, "Process3dMeasureRecipePocketCut | Process3dMeasureRecipeSlotCut", "Process3dMeasureRecipePocketCut | Process3dMeasureRecipeCountersinkCut | Process3dMeasureRecipeSlotCut");
  await replace(path, "type Process3dMeasureRecipeSlotCut {", "type Process3dMeasureRecipeCountersinkCut { recipe: String! bore: String! cutter: String! depth: String! angle: String! }\ntype Process3dMeasureRecipeSlotCut {");
}
for (const name of ["🛰️.proto", "📸️snapshot/🛰️.proto"]) {
  const path = root + name;
  await replace(path, "    Process3dWorkingSolidReference reference = 6;", "    Process3dWorkingSolidReference reference = 6;\n    Process3dWorkingSolidFrustum frustum = 7;");
  await replace(path, "message Process3dWorkingSolidSphere {", "message Process3dWorkingSolidFrustum { double bottom_radius = 1; double top_radius = 2; double height = 3; }\nmessage Process3dWorkingSolidSphere {");
  const text = edits.get(path);
  const match = text.match(/Process3dMeasureRecipeWetCure wet_cure = (\d+);/);
  if (!match) throw Error(`missing recipe index: ${path}`);
  const numbers = [...text.matchAll(/Process3dMeasureRecipe\w+ \w+ = (\d+);/g)].map((item) => Number(item[1]));
  await replace(path, match[0], match[0] + `\n    Process3dMeasureRecipeCountersinkCut countersink_cut = ${Math.max(...numbers) + 1};`);
  await replace(path, "message Process3dMeasureRecipeSlotCut {", "message Process3dMeasureRecipeCountersinkCut { string bore = 1; string cutter = 2; string depth = 3; string angle = 4; }\nmessage Process3dMeasureRecipeSlotCut {");
}
const ts = root + "📸️snapshot/🟦️.ts";
await replace(ts, '{kind:"cylinder";radius:Binary64;height:Binary64}|{kind:"sphere"', '{kind:"cylinder";radius:Binary64;height:Binary64}|{kind:"frustum";bottomRadius:Binary64;topRadius:Binary64;height:Binary64}|{kind:"sphere"');
await replace(ts, 'case"sphere":return{kind:"sphere",radius:parseBinary64(r.radius)};', 'case"frustum":return{kind:"frustum",bottomRadius:parseBinary64(r.bottomRadius),topRadius:parseBinary64(r.topRadius),height:parseBinary64(r.height)};case"sphere":return{kind:"sphere",radius:parseBinary64(r.radius)};');
await replace(ts, '{recipe:"pocketCut";diameter:string;depth:string}|{recipe:"slotCut"', '{recipe:"pocketCut";diameter:string;depth:string}|{recipe:"countersinkCut";bore:string;cutter:string;depth:string;angle:string}|{recipe:"slotCut"');
await replace(ts, 'case"slotCut":return{recipe:"slotCut",', 'case"countersinkCut":return{recipe:"countersinkCut",bore:processText(r.bore),cutter:processText(r.cutter),depth:processText(r.depth),angle:processText(r.angle)};case"slotCut":return{recipe:"slotCut",');
function addBranches(text, discriminator, make) {
  const token = new RegExp(`"const"\\s*:\\s*"${discriminator}"`, "g");
  const positions = [...text.matchAll(token)].map((match) => match.index).reverse();
  for (const pos of positions) {
    let stack = [], quoted = false, escaped = false;
    for (let i = 0; i < pos; i++) {
      const ch = text[i];
      if (quoted) { if (escaped) escaped = false; else if (ch === "\\") escaped = true; else if (ch === '"') quoted = false; }
      else if (ch === '"') quoted = true;
      else if (ch === "{") stack.push(i);
      else if (ch === "}") stack.pop();
    }
    const start = stack.at(-3);
    let depth = 0, end = -1; quoted = false; escaped = false;
    for (let i = start; i < text.length; i++) {
      const ch = text[i];
      if (quoted) { if (escaped) escaped = false; else if (ch === "\\") escaped = true; else if (ch === '"') quoted = false; }
      else if (ch === '"') quoted = true;
      else if (ch === "{") depth++;
      else if (ch === "}" && --depth === 0) { end = i + 1; break; }
    }
    const old = JSON.parse(text.slice(start, end));
    const indent = " ".repeat(start - text.lastIndexOf("\n", start) - 1);
    const next = JSON.stringify(make(old), null, 2).replaceAll("\n", "\n" + indent);
    text = text.slice(0, end) + ",\n" + indent + next + text.slice(end);
  }
  return text;
}
const schemaFiles = ["🔣️.json", "🧬️mutations/🌱create-step/🧬️schema/🔣️.json", "🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", "🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json", "🧬️mutations/🏭create-machine/🧬️schema/🔣️.json"];
for (const name of schemaFiles) {
  const path = root + name;
  let text = await readFile(path, "utf8");
  text = addBranches(text, "cylinder", (old) => ({...old, required:["kind", "bottomRadius", "topRadius", "height"], properties:{kind:{const:"frustum"}, bottomRadius:{type:"number"}, topRadius:{type:"number"}, height:{type:"number"}}}));
  text = addBranches(text, "pocketCut", (old) => ({...old, required:["recipe", "bore", "cutter", "depth", "angle"], properties:{recipe:{const:"countersinkCut"}, bore:{type:"string"}, cutter:{type:"string"}, depth:{type:"string"}, angle:{type:"string"}}}));
  JSON.parse(text);
  edits.set(path, text);
}
for (const [path, text] of edits) await writeFile(path, text);
