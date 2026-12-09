import {readFileSync} from "node:fs";
const fixture=JSON.parse(readFileSync(new URL("./gbxml-name-memo-fixture.json",import.meta.url),"utf8"));
function base(parts){if(parts===null)return null;return parts.map(([kind,text])=>Array.from(text).map(c=>kind==="name"&&!/[A-Za-z0-9_.-]/u.test(c)?"_":kind==="label"&&/\p{Cc}/u.test(c)&&!"\t\n\r".includes(c)?"":c).join("")).join("");}
function allocate(inputs){const used=new Set(),memo=new Map();let probes=0;const out=inputs.map(parts=>{const b=base(parts);if(b===null)return null;let n=memo.get(b)??1;for(;;n++){const value=b+(n===1?"":"-"+n);probes++;if(!used.has(value)){used.add(value);memo.set(b,n+1);return value;}}});return {out,probes};}
const cases=fixture.cases.map(c=>{const r=allocate(c.inputs);if(JSON.stringify(r.out)!==JSON.stringify(c.expected))throw Error(c.name);return {name:c.name,...r};});
const inputs=[];for(let i=0;i<fixture.repetition.repeat;i++)for(const b of fixture.repetition.bases)inputs.push([["text","opening-"],["name",b]]);
console.log(JSON.stringify({cases,repetition:allocate(inputs)}));
