const fs=require("node:fs"),path=require("node:path"),_=require("lodash");
const p=path.resolve(__dirname,"../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🖼️thumbnail-work/🗃️session/🧪️tests/🔣️.csv");
const rows=fs.readFileSync(p,"utf8").trim().split("\n").slice(1),committed={key:"asset",generation:4,revision:5,incarnation:7};
for(const row of rows){const [key,g,r,incarnation,source,want]=row.split(",");const visible=_.isEqual({key,generation:Number(g),revision:Number(r),incarnation:Number(incarnation)},committed)&&source==="true";if(visible!==(want==="true"))throw Error(row)}
console.log(rows.length+" session visibility cases agree with lodash");
