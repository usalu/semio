import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {statSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const [owner, directory] = process.argv.slice(2);
assert.ok(owner && directory);
const absolute = resolve(directory), parent=dirname(absolute);
const {hostFreeForSizingV1} = await import(join(process.cwd(),owner,"📐️elastic","🟦️.ts"));
const observe = (path: string) => {
 const result=spawnSync("repo",["--language=en","tools","exec","--light","python","--","-I","-c","import json,os,sys; p=sys.argv[1]; s=os.statvfs(p); print(json.dumps({'available':s.f_bavail*s.f_frsize,'device':os.stat(p).st_dev}))",path],{encoding:"utf8",timeout:10000});
 assert.equal(result.status,0,result.stderr);
 return JSON.parse(result.stdout) as {available:number;device:number};
};
const target=observe(absolute), outer=observe(parent), missing=join(absolute,"unused-recovery-path");
assert.equal(statSync(absolute).dev,target.device);
assert.notEqual(target.device,outer.device);
const measured=hostFreeForSizingV1(absolute), nearest=hostFreeForSizingV1(missing);
console.log({target,outer,measured,nearest});
const errorAllowance=64*1024**2;
assert.ok(measured && Math.abs(measured.availableBytes-target.available)<errorAllowance);
assert.ok(nearest && Math.abs(nearest.availableBytes-target.available)<errorAllowance);
