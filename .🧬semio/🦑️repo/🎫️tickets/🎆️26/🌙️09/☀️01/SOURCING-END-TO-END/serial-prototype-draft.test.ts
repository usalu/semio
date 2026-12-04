import {readFileSync} from "node:fs";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const patch=readFileSync(new URL("./serial-prototype-driver.patch",import.meta.url),"utf8").split(/(?=^--- a\/)/m);
function proposed(suffix:string):string{
 const section=patch.find(row=>row.startsWith("--- a/")&&row.split("\n")[0]!.endsWith(suffix));
 if(!section)throw Error(`Missing patch ${suffix}`);
 const lines=section.split("\n"),path=lines[0]!.slice(6),source=readFileSync(path,"utf8").split("\n"),out:string[]=[];let pos=0,i=2;
 while(i<lines.length&&lines[i]!.startsWith("@@")){
  const match=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/.exec(lines[i]!)!;const start=Number(match[1])-1;out.push(...source.slice(pos,start));pos=start;i++;
  while(i<lines.length&&!lines[i]!.startsWith("@@")){
   const line=lines[i++]!;if(!line&&i===lines.length)break;const mark=line[0],value=line.slice(1);
   if(mark===" "||mark==="-"){if(source[pos++]!==value)throw Error(`Patch drift ${path}`);}
   if(mark===" "||mark==="+")out.push(value);
  }
 }
 return [...out,...source.slice(pos)].join("\n");
}
const code=proposed("🧮️passes/🟦️.ts"),js=new Bun.Transpiler({loader:"ts"}).transformSync(code),helper=new Function(js.replaceAll("export ","")+";return playgroundComponentPassesV1;")();
const cases=JSON.parse(proposed("🧮️passes/🧪️tests/🔣️.json"));
const body=proposed("🧮️passes/🧪️tests/🟦️.test.ts").split("\n").filter(line=>!line.startsWith("import ")).join("\n");
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(body);
new Function("test","expect","Database","Ajv","cases","playgroundComponentPassesV1",compiled)(test,expect,Database,Ajv,cases,helper);
