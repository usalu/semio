import sharp from "sharp";
import {createHash} from "node:crypto";
import {writeFile} from "node:fs/promises";
const png=await sharp({create:{width:2050,height:1,channels:4,background:{r:31,g:127,b:209,alpha:1}}}).png().toBuffer();
const fixture={image:{width:2050,height:1,mediaType:"image/png",source:{kind:"inline",hash:createHash("sha256").update(png).digest("hex"),data:png.toString("base64")}},cases:[{name:"all",selection:null,expected:[2050,2050]},{name:"first",selection:[0],expected:[2050,2048]},{name:"second",selection:[1],expected:[2048,2050]},{name:"none",selection:[],expected:[2048,2048]}],ordinals:[0,1,63,64,1023],outside:[1024,2048]};
await writeFile("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🧪️tests/🔣️selection.json",JSON.stringify(fixture,null,2)+"\n");
