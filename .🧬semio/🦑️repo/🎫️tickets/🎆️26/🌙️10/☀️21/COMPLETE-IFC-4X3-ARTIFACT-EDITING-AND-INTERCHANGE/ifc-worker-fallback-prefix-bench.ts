import { performance } from "node:perf_hooks";
import { resolve } from "node:path";
const { detectIfcEdition } = await import(resolve(process.argv[2], "edition.ts"));
const start = "ISO-10303-21;\n";
const header = "HEADER;\nFILE_DESCRIPTION(('";
const tail = "'),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4X3_ADD2'));\nENDSEC;\n";
const variants = [
 ["comment", (n) => start+"/*"+"*x".repeat(n / 2)+"*/\n"+header+tail],
 ["string", (n) => start+header+"a".repeat(n)+tail],
 ["escaped", (n) => start+header+"''".repeat(n / 2)+tail],
 ["unicode", (n) => start+header+"\\X2\\0041\\X0\\".repeat(Math.floor(n/14))+tail],
 ["broken", (n) => start+"/*"+"*x".repeat(n / 2)],
];
for (const limit of [8192, 16384, 32768, 65536]) for (const [name,text] of variants) {
 const input=text(limit-256);
 const times=[];
 for(let i=0;i<101;i++){
  const start=performance.now();
  try{const edition=detectIfcEdition(input);if(edition!=="IFC4X3_ADD2") throw Error(edition);}catch(e){if(name!=="broken")throw e;}
  times.push(performance.now()-start);
 }
 const first=times.shift();
 times.sort((a,b)=>a-b);
 console.log(JSON.stringify({limit,name,bytes:new TextEncoder().encode(input).length,first,p95:times[94],max:times.at(-1)}));
}
