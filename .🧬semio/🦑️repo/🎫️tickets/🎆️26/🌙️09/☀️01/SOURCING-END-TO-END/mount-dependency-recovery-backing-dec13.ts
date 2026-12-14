import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {existsSync, lstatSync, readFileSync, readdirSync, statSync, statfsSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const [external, output] = process.argv.slice(2);
assert.ok(external && output);
const root = process.cwd();
assert.ok(existsSync(join(root, "MODULE.bazel")));
const mount = join(root, ".cache", "b", "d");
const image = join(external, "dependencies-host.sparsebundle");
const emptyDestination = () => {
  const stat = lstatSync(mount);
  assert.ok(stat.isDirectory() && !stat.isSymbolicLink());
  assert.equal(stat.dev, statSync(resolve(mount, "..")).dev);
  assert.deepEqual(readdirSync(mount), []);
};
const call = (label: string, args: string[]) => {
  const result = spawnSync("repo", ["--language=en","tools","exec","--light","diskutil","--",...args], {encoding:"utf8",timeout:60000,maxBuffer:64000});
  writeFileSync(join(output,label+".log"),(result.stdout??"")+(result.stderr??""),{flag:"wx"});
  assert.equal(result.status,0,result.error?.message??result.stderr);
};

emptyDestination();
const externalSpace = statfsSync(external,{bigint:true});
const logicalBytes = 40n * 1024n ** 3n;
assert.ok(externalSpace.bavail * externalSpace.bsize > logicalBytes);
assert.ok(!existsSync(image));
call("create-dependencies-backing",["image","create","blank","--format","UDSB","--size","40g","--volumeName","Semio Sourcing Dependencies Backing","--fs","APFS",image]);
assert.ok(lstatSync(image).isDirectory());
emptyDestination();
call("attach-dependencies-backing",["image","attach","--plist","--nobrowse","--mountPoint",mount,image]);
const mounted = lstatSync(mount);
const volume = statfsSync(mount,{bigint:true});
assert.ok(mounted.dev !== statSync(resolve(mount,"..")).dev);
assert.ok(volume.bavail * volume.bsize > 29n * 1024n ** 3n);
assert.ok(readFileSync(join(output,"attach-dependencies-backing.log"),"utf8").includes(mount));
const result = {image,mount,device:mounted.dev,freeBytes:String(volume.bavail*volume.bsize)};
writeFileSync(join(output,"dependencies-backing.json"),JSON.stringify(result,null,2)+"\n",{flag:"wx"});
console.log(result);
