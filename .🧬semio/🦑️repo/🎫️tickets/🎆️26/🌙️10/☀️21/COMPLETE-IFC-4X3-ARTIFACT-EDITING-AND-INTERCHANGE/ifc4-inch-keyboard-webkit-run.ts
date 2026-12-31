/** ⌨️ Verifies the official IFC4 exact keyboard snap workflow in system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const folder=import.meta.dirname,runner=resolve(folder,"ifc4-inch-measurement-webkit-run.ts");
const path="./ifc4-inch-keyboard-webkit-probe.js";
const original=readFileSync(resolve(folder,"ifc4-inch-measurement-webkit-probe.js"),"utf8");
const first=original.indexOf('    const canvas=get("view");'),last=original.indexOf('    mark("edit");',first);
assert.ok(first>0&&last>first);
const probe=original.slice(0,first)+"    const canvas=get(\"view\");\n    canvas.scrollIntoView({block:\"center\"});\n    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));\n    canvas.focus();\n    if(document.activeElement!==canvas)throw Error(\"canvas did not take focus\");\n    const key=(value,shiftKey=false)=>canvas.dispatchEvent(new KeyboardEvent(\"keydown\",{key:value,shiftKey,bubbles:true,cancelable:true}));\n    const advance=async (reverse=false)=>{\n      const prior=measure();\n      key(reverse?\"V\":\"v\",reverse);\n      return wait(()=>measure()!==prior&&measure().includes(\"Visible vertex\")&&measure(),\"cycle\");\n    };\n    const vertices=[];\n    for(let i=0;i<16;i++){\n      const label=await advance();\n      if(vertices.includes(label))break;\n      vertices.push(label);\n    }\n    const coords=text=>{\n      const found=/X (-?[0-9.]+) m, Y (-?[0-9.]+) m, Z (-?[0-9.]+) m/.exec(text);\n      if(!found)throw Error(\"missing vertex coordinates\");\n      return found.slice(1).map(Number);\n    };\n    let pair;\n    for(const a of vertices)for(const b of vertices){\n      const p=coords(a),q=coords(b);\n      if(p[0]===q[0]&&p[1]===q[1]&&Math.abs(Math.abs(p[2]-q[2])-3.048)<1e-8)pair=[a,b];\n    }\n    if(!pair)throw Error(\"vertical source edge not found\");\n    const choose=async expected=>{\n      for(let i=0;i<=vertices.length&&measure()!==expected;i++)await advance();\n      if(measure()!==expected||get(\"measure-vertex-marker\").hidden)throw Error(\"candidate unavailable\");\n      key(\"Enter\");\n    };\n    await choose(pair[0]);\n    await wait(()=>/original mesh vertex.*second/i.test(measure()),\"exact first point\");\n    await enabled(\"download-preview\");\n    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));\n    await choose(pair[1]);\n"+original.slice(last);
await Bun.write(resolve(folder,"🗑️generated",path),probe);
const source=readFileSync(runner,"utf8"),anchor="./ifc4-inch-measurement-webkit-probe.js";
assert.equal(source.split(anchor).length,2);
plugin({name:"inch-keyboard-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-inch-measurement-webkit-run[.]ts$/u},()=>({
    contents:source.replace(anchor,"./🗑️generated/"+path.slice(2)),loader:"ts",resolveDir:dirname(runner),
  }));
}});
await import(pathToFileURL(runner).href);
