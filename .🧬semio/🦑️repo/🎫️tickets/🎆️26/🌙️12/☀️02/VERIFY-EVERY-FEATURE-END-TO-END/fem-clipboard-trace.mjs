import {appendFileSync,mkdirSync} from "node:fs";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";

const full=process.argv.includes("--full"),matrix=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3"),out=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated/"+(full?"fem-full-clipboard-trace":"fem-checkpoint-clipboard-trace"));
mkdirSync(out,{recursive:true});
const {Ctx}=await import(pathToFileURL(join(matrix,"lib.mjs")).href),record=row=>appendFileSync(join(out,"trace.jsonl"),JSON.stringify(row)+"\n");
for(const name of ["selectRow","openPalette","argIds","performVerb"]){const original=Ctx.prototype[name];Ctx.prototype[name]=async function(...args){let result,error;try{result=await original.apply(this,args);return result;}catch(e){error=String(e);throw e;}finally{try{const state=await this.page.evaluate(()=>({selected:[...document.querySelectorAll('[aria-selected="true"],[aria-checked="true"]')].map(e=>({id:e.id,text:e.textContent?.trim().slice(0,100)})).slice(0,30),paste:[...document.querySelectorAll('[id*="action.paste"]')].map(e=>({id:e.id,disabled:e.disabled??null,aria:e.getAttribute("aria-disabled"),value:e.value??null,text:e.textContent?.trim().slice(0,100)}))}));record({method:name,args:args.map(value=>value instanceof RegExp?String(value):typeof value==="object"?JSON.stringify(value,(_k,v)=>typeof v==="function"?"[function]":v):value),result:result??null,error:error??null,state});}catch(e){record({method:name,error:String(e)});}}};}
process.argv=[process.argv[0],join(matrix,"run.mjs"),"2d","--only",full?"selection,history,clipboard":"ckp.commit,ckp.create-alternative,ckp.switch-alternative,ckp.checkout,clipboard","--boot-timeout","90","--append","--out",out];
await import(pathToFileURL(join(matrix,"run.mjs")).href);
