import assert from "node:assert/strict";
export function filterAxisCarriers(source:string):string{
 const original='   if(!ifcIsSubtype(p.name,"IFCPRODUCT")||p.args[6]?.kind!=="reference")continue;\n   const shape=graph.lookup(p.args[6].value);if(!shape||shape.name!=="IFCPRODUCTDEFINITIONSHAPE")continue;';
 const updated='   const representation=p.args[6];\n   if(representation?.kind!=="reference")continue;\n   const shape=graph.lookup(representation.value);\n   if(shape?.name!=="IFCPRODUCTDEFINITIONSHAPE"||!ifcIsSubtype(p.name,"IFCPRODUCT"))continue;';
 assert.equal(source.split(original).length,2);
 return source.replace(original,()=>updated);
}
