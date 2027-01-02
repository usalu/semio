import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
const fixture=JSON.parse(await readFile(process.argv[2],"utf8"));
const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_PATH??chromium.executablePath()});
try {
 const page=await browser.newPage();
 const results=await page.evaluate(fixture=>fixture.cases.map(row=>{
  const source=`<svg>${fixture.open.repeat(row.depth-1)}${fixture.content}${fixture.close.repeat(row.depth-1)}</svg>`;
  const document=new DOMParser().parseFromString(source,"image/svg+xml");
  if(document.querySelector("parsererror"))throw Error(`Chrome rejected ${row.name}`);
  let maximum=0;const work=[[document.documentElement,1]];
  while(work.length){const [node,depth]=work.pop();maximum=Math.max(maximum,depth);for(const child of node.children)work.push([child,depth+1]);}
  return {name:row.name,maximum,admitted:maximum<=fixture.limit};
 }),fixture);
 for(let i=0;i<results.length;i++)if(results[i].maximum!==fixture.cases[i].depth||results[i].admitted!==fixture.cases[i].admitted)throw Error(`depth mismatch ${results[i].name}`);
 console.log(results);
}finally{await browser.close();}
