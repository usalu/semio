import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {addRuntimePreloadV1} from "./runtime-preload-plan";
const anchor='<script type="module" crossorigin src="/bootstrap.js"></script>',hint='<link rel="modulepreload" crossorigin href="/runtime.js">';
const cases=[{name:"single bootstrap",html:"<head>"+anchor+"</head>",valid:true},{name:"missing bootstrap",html:"<head></head>",valid:false},{name:"duplicate bootstrap",html:anchor+anchor,valid:false},{name:"existing hint",html:hint+anchor,valid:false}];
for(const c of cases)test(c.name,()=>{
 const db=new Database(":memory:"),count=(s:string,t:string)=>(s.length-s.replaceAll(t,"").length)/t.length;
 const oracle=db.query("select ? = 1 and ? = 0 as ok").get(count(c.html,anchor),count(c.html,'href="/runtime.js"')) as {ok:number};db.close();
 let output="";try{output=addRuntimePreloadV1(c.html,"/runtime.js","/bootstrap.js")}catch{}
 expect(Boolean(oracle.ok)).toBe(c.valid);expect(Boolean(output)).toBe(c.valid);
 if(c.valid){expect(output.replace(hint+"\n    ","")).toBe(c.html);expect(output.indexOf(hint)).toBeLessThan(output.indexOf(anchor))}
});
