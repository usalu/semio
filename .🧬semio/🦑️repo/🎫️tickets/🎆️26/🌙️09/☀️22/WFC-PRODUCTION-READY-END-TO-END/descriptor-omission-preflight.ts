import { findPluginCargoFiles, parseComponentSourceOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
const root=process.cwd(), manifests=findPluginCargoFiles(root), found=[];
for(const manifest of manifests){ if(!["🎬️video", "📄️documents", "🪺️nest", "📘️pdf/🧩️shards"].some(s=>manifest.includes(s))) continue; try { found.push({manifest, ...parseComponentSourceOwnerV1(manifest,root)}); } catch(error) { found.push({manifest,error:String(error)}); } }
console.log(JSON.stringify({total:manifests.length,found},null,2));
