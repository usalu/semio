/** 🎨️ Independent colord/WCAG oracle for actual resolved native theme colors. */
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {colord,extend} from "colord";
import a11y from "colord/plugins/a11y";
extend([a11y]);
const fixture="🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🚦️status-roles/contrast-cases.txt";
const cases=readFileSync(fixture,"utf8").trim().split("\n").map(line=>{const [role,surface,min]=line.split(" ");return {role,surface,min:Number(min)};});
const run=spawnSync(process.argv[2],[],{encoding:"utf8"});if(run.status!==0)throw Error(run.stderr);
const found=new Map(run.stdout.trim().split("\n").map(line=>{const [appearance,role,surface,...channels]=line.split(" ");return [[appearance,role,surface].join("/"),channels.map(Number)];}));
const fails=[];for(const appearance of ["dark","light"])for(const row of cases){const key=[appearance,row.role,row.surface].join("/"),c=found.get(key);if(!c)throw Error("missing "+key);const ratio=colord({r:c[0],g:c[1],b:c[2]}).contrast({r:c[3],g:c[4],b:c[5]});if(ratio<row.min)fails.push({key,ratio,foreground:c.slice(0,3),background:c.slice(3)});}
console.log(JSON.stringify({version:1,checks:cases.length*2,fails}));if(fails.length)process.exitCode=1;
