import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
const fixture=JSON.parse(await readFile(process.argv[2],"utf8"));
const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_PATH??chromium.executablePath()});
try {
 const page=await browser.newPage();
 const results=await page.evaluate(fixture=>fixture.cases.map(row=>{
  const source=fixture.prefix+fixture.rectangle.repeat(row.rectangles)+fixture.unsupported+fixture.suffix;
  const document=new DOMParser().parseFromString(source,"image/svg+xml");
  if(document.querySelector("parsererror"))throw Error(`Chrome rejected ${row.name}`);
  return {name:row.name,rectangles:document.querySelectorAll("rect").length,foreign:document.querySelectorAll("foreignObject").length};
 }),fixture);
 for(let i=0;i<results.length;i++)if(results[i].rectangles!==fixture.cases[i].rectangles||results[i].foreign!==1)throw Error(`SVG fixture mismatch ${results[i].name}`);
 console.log(results);
}finally{await browser.close();}
