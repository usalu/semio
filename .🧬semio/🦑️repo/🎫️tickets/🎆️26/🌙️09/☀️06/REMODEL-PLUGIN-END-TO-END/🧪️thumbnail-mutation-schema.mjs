import {createRequire} from "node:module";
import {join,resolve,dirname} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
const ticket=dirname(fileURLToPath(import.meta.url)), repo=resolve(ticket,"../../../../../../..");
const require=createRequire(join(repo,"package.json")), Ajv2020=require("ajv/dist/2020").default;
const root=join(repo,"✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const thumb=join(root,"📸️snapshot/🖼️thumbnails/🔣️.json");
for(const [folder,kind] of [["🖇️bind-thumbnail","bindThumbnail"],["🧹️unbind-thumbnail","unbindThumbnail"]]){
 const file=join(root,"🧬️mutations",folder,"🧬️schema/🔣️.json");
 const ajv=new Ajv2020({strict:false,validateSchema:false});ajv.addSchema(read(thumb),pathToFileURL(thumb).href);
 const validate=ajv.compile({...read(file),$id:pathToFileURL(file).href});
 const good={mutation:kind,assetId:"frame",binding:{sourceContentId:"source-a",recipe:"rgba-box-png-v1",blob:null,failure:"decode-failed"}};
 if(!validate(good))throw Error(folder+": valid "+JSON.stringify(validate.errors));
 const bad={...good,binding:{...good.binding,failure:null}};
 if(validate(bad))throw Error(folder+": missing result accepted");
 console.log(folder,"valid/invalid schema cases pass");
}
