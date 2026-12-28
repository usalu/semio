import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import texts from "../texts.json";
import { startPage } from "../page-start.js";

test("waiting-update states follow the shared schema and shell save status",async()=>{
 const {$schema,...definition}=schema,valid=new Ajv({strict:false}).compile(definition),listeners=new Map<string,(event:any)=>void>();
 const body={children:[] as any[],prepend(element:any){this.children.unshift(element);},appendChild(element:any){this.children.push(element);}};
 const document={body,documentElement:{lang:"",removeAttribute(){}},createElement(){return {textContent:"",setAttribute(){},remove(){},appendChild(){}};},querySelector(){return null;}};
 const registration={waiting:{},addEventListener(){}};
 const store={controller:{},register:async()=>registration,ready:Promise.resolve(registration),addEventListener(){}};
 const window={navigator:{languages:["en"],serviceWorker:store},document,location:{reload(){}},console,sessionStorage:{removeItem(){}},setTimeout(){return 1;},addEventListener(type:string,handler:(event:any)=>void){listeners.set(type,handler);}};
 await startPage(window as any,texts.page,async()=>{},undefined);
 expect(body.children[0].textContent).toBe(texts.page.update.unsaved.en);
 for(const row of fixture.cases){expect(valid(row.state),JSON.stringify(valid.errors)).toBe(true);listeners.get("semio:update-protection")!({detail:row.state});expect(body.children[0].textContent).toBe(texts.page.update[row.message as keyof typeof texts.page.update].en);}
 listeners.get("semio:update-protection")!({detail:{blocked:"no",failed:false}});expect(body.children[0].textContent).toBe(texts.page.update.failed.en);
});
