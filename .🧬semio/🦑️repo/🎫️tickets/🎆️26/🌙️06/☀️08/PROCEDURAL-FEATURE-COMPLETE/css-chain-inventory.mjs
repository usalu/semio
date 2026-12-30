import {readFileSync,existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
const seen=new Set();
function visit(path){if(seen.has(path))return;seen.add(path);const text=readFileSync(path,"utf8");for(const line of text.split("\n")){if(/url\(/u.test(line))console.log(path+": "+line.trim());for(const match of line.matchAll(/@import\s+["'](\.{1,2}\/[^"']+)["']/gu)){const next=resolve(dirname(path),match[1]);if(existsSync(next))visit(next);}}}
visit(resolve("🏢️semio-tech/🎡️play/🎨️globals.css"));console.log(`stylesheets ${seen.size}`);
