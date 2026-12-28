import fs from "node:fs";
const png=Buffer.from([137,80,78,71,13,10,26,10]);const webp=Buffer.from([82,73,70,70,0,0,0,0,87,69,66,80,0]);const bad=Buffer.from("not-webp-data");
const image=(header,mime,length=header.length)=>({header:header.toString("base64"),mime,length});
const uri=(header,mime)=>"data:"+mime+";base64,"+header.toString("base64");
const a=image(png,"image/png"), b=image(webp,"image/webp"), c=image(bad,"image/webp"), large=image(webp,"image/webp",49153);
const cases=[{name:"extension",images:[a,b],core:0,extension:1,scene:1,preview:uri(webp,"image/webp")},{name:"extension-only",images:[b],core:null,extension:0,scene:0,preview:uri(webp,"image/webp")},{name:"wrong-type",images:[a,a],core:0,extension:1,scene:0,preview:uri(png,"image/png")},{name:"corrupt",images:[a,c],core:0,extension:1,scene:0,preview:uri(png,"image/png")},{name:"missing",images:[a],core:0,extension:2,scene:0,preview:uri(png,"image/png")},{name:"large-webp-thumbnail-fallback",images:[a,large],core:0,extension:1,scene:1,preview:uri(png,"image/png")},{name:"large-webp-no-core",images:[large],core:null,extension:0,scene:0,preview:null}];
fs.writeFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/webp-preview.json',JSON.stringify({cases},null,2)+"\n");
