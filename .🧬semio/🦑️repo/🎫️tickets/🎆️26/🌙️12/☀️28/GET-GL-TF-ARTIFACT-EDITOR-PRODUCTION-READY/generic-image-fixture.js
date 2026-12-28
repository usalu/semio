import fs from "node:fs";
const png=Buffer.from([137,80,78,71,13,10,26,10]);const thumbnail="data:image/png;base64,"+png.toString("base64");
const uris=["data:application/octet-stream;base64,"+png.toString("base64"),"data:application/octet-stream,"+Array.from(png,b=>"%"+b.toString(16).padStart(2,"0")).join("")];
const cases=uris.map(uri=>({document:{asset:{version:"2.0"},images:[{mimeType:"image/png",uri}],textures:[{source:0}]},thumbnail}));
fs.writeFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/generic-image.json',JSON.stringify({cases},null,2)+"\n");
