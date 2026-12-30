import {renderStartPageV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts";
const title = {en:"Studio",de:"Studio"};
const purpose = {en:"Open workspace",de:"Arbeitsbereich öffnen"};
process.stdout.write(renderStartPageV1({version:1,title,purpose,icon:"",budgetBytes:1000,editors:["draw","bim","cad","gis"].map(variant=>({variant,name:title,purpose,picture:""}))}));
