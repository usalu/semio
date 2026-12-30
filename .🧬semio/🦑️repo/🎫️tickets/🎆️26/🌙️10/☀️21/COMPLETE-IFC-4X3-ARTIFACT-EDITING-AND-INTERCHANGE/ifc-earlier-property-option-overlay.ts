import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const panel=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts");
export const preimage="0f2589cee17770766cde5d6d08b5540c74e6e02d303abe56be9a7ef5e3a2cec3";
export function stablePropertyOptionsSource(source:string):string {
  const anchors=[
    [
      ' const render=()=>{\n  if(!owner){cancel.hidden=true;checkButton.hidden=true;return;}',
      ' let renderedOptions: {rows:typeof rows;page:number;language:Language|undefined;eligible:string}|undefined;\n const render=()=>{\n  if(!owner){renderedOptions=undefined;cancel.hidden=true;checkButton.hidden=true;return;}',
    ],
    [
      "  const options=rows.slice(page*pageSize,(page+1)*pageSize).map(item=>{const option=doc.createElement(\"option\");option.value=rowKey(item);option.textContent=(item.setName || \"#\"+item.set)+\" · \"+item.name+(eligible===rowKey(item)&&allowEditing?\"\":text?\" (\"+text.readOnly+\")\":\"\");return option;});\n  selector.replaceChildren(...options);if(selected)selector.value=selected;",
      "  if(renderedOptions?.rows!==rows||renderedOptions.page!==page||renderedOptions.language!==language||renderedOptions.eligible!==eligible){\n   const options=rows.slice(page*pageSize,(page+1)*pageSize).map(item=>{\n    const option=doc.createElement(\"option\"),key=rowKey(item);\n    option.value=key;\n    option.textContent=(item.setName||\"#\"+item.set)+\" · \"+item.name+(eligible===key&&allowEditing?\"\":text?\" (\"+text.readOnly+\")\":\"\");\n    return option;\n   });\n   selector.replaceChildren(...options);\n   renderedOptions={rows,page,language,eligible};\n  }\n  if(selected&&selector.value!==selected)selector.value=selected;",
    ],
  ] as const;
  for(const [a,b] of anchors){
    if(source.split(a).length!==2)throw Error("stable option anchor: "+a.slice(0,100));
    source=source.replace(a,b);
  }
  return source;
}
export function register():void {
  const original=readFileSync(panel,"utf8");
  if(createHash("sha256").update(original).digest("hex")!==preimage)throw Error("Property option preimage changed");
  const source=stablePropertyOptionsSource(original);
  plugin({name:"stable-property-options",setup(build){build.onLoad({filter:/earlier-property-panel[.]ts$/},({path})=>path===panel?{contents:source,loader:"ts",resolveDir:dirname(panel)}:undefined);}});
}
