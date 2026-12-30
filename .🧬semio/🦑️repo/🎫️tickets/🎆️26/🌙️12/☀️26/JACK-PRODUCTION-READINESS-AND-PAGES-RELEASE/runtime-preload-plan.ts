import assert from "node:assert/strict";
/** 🚀️ Adds one same-realm runtime module hint to the exact bootstrap document. */
export function addRuntimePreloadV1(html:string,runtime:string,bootstrap:string):string{
 assert(runtime.startsWith("/")&&bootstrap.startsWith("/")&&!/[<>"'\s]/u.test(runtime+bootstrap));
 const anchor='<script type="module" crossorigin src="'+bootstrap+'"></script>';
 assert.equal(html.split(anchor).length,2,"Expected exactly one bootstrap module");
 assert(!html.includes('href="'+runtime+'"'),"Runtime already hinted");
 return html.replace(anchor,'<link rel="modulepreload" crossorigin href="'+runtime+'">\n    '+anchor);
}
