/** 🧾️ Bounded source admission: size limit and literal DOCTYPE entities, expanded before XML parsing so no parser ever expands them. */
export const SVG_IMPORT_LIMITS={sourceBytes:16_777_216,entities:64,entityBytes:1_048_576,elements:100_000,depth:256,cssBytes:1_048_576,cssRules:4096,imagePixels:16_777_216} as const;
export function admitSvgSource(source:string):string {
  if(source.length>SVG_IMPORT_LIMITS.sourceBytes)throw new Error("drawing.import.svg-source-exceeds-the-size-limit");
  const prolog=/^(?:\s|<\?[\s\S]*?\?>|<!--[\s\S]*?-->)*/.exec(source)![0].length;
  if(!source.startsWith("<!DOCTYPE",prolog))return source;
  const doctype=/^<!DOCTYPE(?:"[^"]*"|'[^']*'|[^"'\[>])*(?:\[((?:"[^"]*"|'[^']*'|<!--[\s\S]*?-->|[^"'\]])*)\]\s*)?>/.exec(source.slice(prolog));
  if(!doctype)throw new Error("drawing.import.unclosed-svg-document-type-declaration");
  const subset=(doctype[1]??"").replace(/<!--[\s\S]*?-->/g,""),entities=new Map<string,string>();
  for(const [declaration] of subset.matchAll(/<!ENTITY(?:"[^"]*"|'[^']*'|[^"'>])*>/g)){
    const match=/^<!ENTITY\s+([A-Za-z_][\w.\-]*)\s+(?:"([^"&<%]*)"|'([^'&<%]*)')\s*>$/.exec(declaration);
    if(!match)throw new Error("drawing.import.only-literal-svg-entities-are-supported");
    if(!entities.has(match[1]!))entities.set(match[1]!,match[2]??match[3]!);
    if(entities.size>SVG_IMPORT_LIMITS.entities)throw new Error("drawing.import.svg-declares-too-many-entities");
  }
  let added=0;
  const body=source.slice(prolog+doctype[0].length).replace(/&([A-Za-z_][\w.\-]*);/g,(reference,name:string)=>{
    const value=entities.get(name);if(value===undefined)return reference;
    added+=value.length;if(added>SVG_IMPORT_LIMITS.entityBytes)throw new Error("drawing.import.svg-entity-expansion-exceeds-the-limit");
    return value;
  });
  return source.slice(0,prolog)+body;
}
