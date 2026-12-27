import {expect,spyOn,test} from "bun:test";
import picomatch from "picomatch";
import {GlobV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import {semioSelectFilesV1} from "../🟦️.ts";
import fixture from "./exclusion-ranges.json";

test("prefix bounded exclusions agree with independent glob oracle",()=>{
 const files=[...fixture.inventory].sort();for(const row of fixture.cases){const include=row.include.map(pattern=>picomatch(pattern,{dot:true})),exclude=row.exclude.map(pattern=>picomatch(pattern,{dot:true})),expected=files.filter(path=>include.some(match=>match(path))&&!exclude.some(match=>match(path)));expect(semioSelectFilesV1(files,row.include,row.exclude),row.name).toEqual(expected)}
});

test("many unrelated literal exclusions do not scan every chosen path",()=>{
 const files=Array.from({length:125},(_,i)=>"owner/"+String(i).padStart(4,"0")+".ts"),exclude=Array.from({length:38338},(_,i)=>"other/"+String(i).padStart(5,"0")+".ts"),spy=spyOn(GlobV1.prototype,"match");try{expect(semioSelectFilesV1(files,["owner/**"],exclude)).toEqual(files);expect(spy.mock.calls.length).toBeLessThan(1000)}finally{spy.mockRestore()}
});
