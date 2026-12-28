const fs=require("node:fs"),postcss=require("postcss"),assert=require("node:assert/strict");
const cases=require(process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/documents.json");
const css=postcss.parse(fs.readFileSync("🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css","utf8"));
const failures=[];
css.walkRules(rule=>{
 if(!/semio-(block-list-host|palette)|role="form"/.test(rule.selector))return;
 rule.walkDecls(d=>{
  if((d.prop==="display"&&d.value==="none"&&rule.selector.includes("shared-border-overlay"))||
    (/^border(-top|-bottom|-left|-inline-start)?$/.test(d.prop)&&d.value!=="0")||
    (/^margin/.test(d.prop)&&d.value!=="0")||
    (d.prop==="outline"&&!rule.selector.includes("focus-visible"))||
    (d.prop==="gap"&&parseFloat(d.value)!==cases.gap&&!/button|checkbox-wrapper/.test(rule.selector)))failures.push([d.source.start.line,d.prop,d.value]);
 });
});
console.log("Document style exceptions",failures.length,failures.slice(0,6));
assert.equal(failures.length,0);

const ts=require("typescript"),Ajv=require("ajv");
const dir="🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome";
const code=fs.readFileSync(dir+"/shared-border.ts","utf8");
const out={};
Function("exports",ts.transpileModule(code.slice(code.indexOf("const verticalSides"),code.indexOf("const allSides")), {compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText)(out);
const fixtures=JSON.parse(fs.readFileSync(dir+"/scroll-seams.json"));
const ajv=new Ajv();
for(const row of fixtures){
 const rect={top:row.start,bottom:row.end,left:row.start,right:row.end};
 const bounds={top:100,bottom:200,left:100,right:200};
 out.snapClippedCellEdges(rect,bounds,{...bounds,[row.edge]:row.clip},row.borderless?[]:[row.edge]);
 const vertical=row.edge==="top"||row.edge==="bottom";
 const pair=vertical?[rect.top,rect.bottom]:[rect.left,rect.right];
 assert(ajv.validate({const:row.expected},pair));
 assert.deepEqual(vertical?[rect.left,rect.right]:[rect.top,rect.bottom],[row.start,row.end]);
}
console.log("Passed",fixtures.length,"scroll seam cases");
