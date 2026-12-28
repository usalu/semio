const assert=require("node:assert/strict"),fs=require("node:fs");
const [law,grid]=["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-column-model/🔣️.json", "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-row-grid/🔣️.json"].map(file=>JSON.parse(fs.readFileSync(file,"utf8")));
async function run(){
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
   const page=await browser.newPage({viewport:grid.viewport});
   for (const dir of ["ltr","rtl"]) for (const test of law.templates){
     const result=await page.evaluate(({test,grid,dir})=>{
       const {template,columns,actions,leading,trailing,rowPx}=test;
       document.body.style.margin="0";
       document.body.replaceChildren();
       const row=document.createElement("div");
       row.dir=dir;
       row.style.cssText="display:grid;grid-template-columns:"+template+";height:"+rowPx+"px;margin-top:"+rowPx+"px";
       document.body.append(row);
       for(let i=0;i<columns+Number(!!leading)+Number(!!trailing);i++)row.append(document.createElement("div"));
       const strip=document.createElement("div");
       if(actions)row.append(strip);
       strip.style.display="flex";
       for(let i=actions;i>0;i--){
          const cell=document.createElement("button");
          cell.style.cssText="flex:1;min-width:0;padding:0;border:0";
          cell.dataset.slot=String(i);
          strip.append(cell);
       }
       const slots=[...strip.children].reverse().map(b=>{const r=b.getBoundingClientRect();return {x:dir==="rtl"?innerWidth-r.right:r.x,y:r.y-rowPx,size:r.width,slot:Number(b.dataset.slot)}});
       const hits=grid.expected.clicks.slice(0,2).map(p=>document.elementFromPoint(dir==="rtl"?innerWidth-p.x:p.x,p.y)?.dataset.slot);
       return {slots,hits,width:strip.getBoundingClientRect().width};
     },{test,grid,dir});
     assert.equal(result.width, test.actions*test.rowPx);
     if(test.actions===2&&test.rowPx===grid.metrics.rowHeightPx){
       assert.deepEqual(result.slots,grid.expected.actionSlots);
       assert.deepEqual(result.hits,["2","1"]);
     }
   }
   console.log("Verified",2*law.templates.length,"grid layouts");
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.stack);process.exitCode=1});
