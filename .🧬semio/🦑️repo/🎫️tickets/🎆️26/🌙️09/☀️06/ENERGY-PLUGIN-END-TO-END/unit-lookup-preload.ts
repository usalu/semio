/** 🧊️ Bun preload of the frozen serve: the unit cache leaves `SEMIO_COMPILER_RESOURCE_ROOT` out of an entry's inputs but still compares it on lookup, so about a
 * fifth of the units miss in every run (BIM blocker g1-m15-392). The comparison skips that one variable, in the loaded store and in the wrapper's sealed copy.
 * It matches by path suffix because a source-cut run loads the tooling from its own overlay.
 * @see ../../../🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/unit-cache-early-cutoff-1223.md */
import {readFileSync} from "node:fs";

const anchor = "if(entry.environment.some(row=>{const value=context.environment[row.name];";
const fixed = 'if(entry.environment.some(row=>{if(row.name==="SEMIO_COMPILER_RESOURCE_ROOT")return false;const value=context.environment[row.name];';
const seal = "const data=readFileSync(path);files.set(path,data);";
const rewrite = (text: string, from: string, to: string, path: string): string => {
  if (!text.includes(from)) throw Error("unit lookup preload: anchor is gone in " + path);
  return text.replace(from, () => to);
};

Bun.plugin({name: "energy-unit-lookup", setup(build) {
  build.onLoad({filter: /🗃️unit-cache\/💾️store\/🟦️\.ts$/u}, ({path}) => ({contents: rewrite(readFileSync(path, "utf8"), anchor, fixed, path), loader: "ts"}));
  build.onLoad({filter: /🗃️unit-cache\/🏛️seal\/🟦️\.ts$/u}, ({path}) => ({loader: "ts", contents: rewrite(readFileSync(path, "utf8"), seal,
    `const data=path.endsWith("/💾️store/🟦️.ts")&&path.includes("unit-cache")?Buffer.from(readFileSync(path,"utf8").replace(${JSON.stringify(anchor)},()=>${JSON.stringify(fixed)})):readFileSync(path);files.set(path,data);`, path)}));
}});
