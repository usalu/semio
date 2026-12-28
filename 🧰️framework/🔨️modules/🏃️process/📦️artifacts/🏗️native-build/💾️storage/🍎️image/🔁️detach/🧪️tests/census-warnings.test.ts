import {expect,test} from "bun:test";
import {isAbsolute,relative} from "node:path";
import {requireNativeImageCensusV1} from "../🟦️.ts";
import vectors from "./census-warnings.json";

test.each(vectors.cases)("$name", row => {
 const stderr=row.before+("silent" in row?"":vectors.warning)+row.after,expected={acceptedStatuses:[0,1],holderCensus:true} as const;
 const ask=()=>requireNativeImageCensusV1("lsof",["-F","pc","--",...row.paths],{status:1,signal:null,stdout:"",stderr},expected);
 const under=(path:string,mount:string)=>{const step=relative(mount,path);return step===""||!step.startsWith("..")&&!isAbsolute(step);};
 const named=[...stderr.matchAll(/file system (.+)$/gmu)].map(match=>match[1]!);
 if(row.harmless){expect(ask()).toBe("");expect(row.paths.some(path=>named.some(mount=>under(path,mount)))).toBe(false);}
 else expect(ask).toThrow();
});
