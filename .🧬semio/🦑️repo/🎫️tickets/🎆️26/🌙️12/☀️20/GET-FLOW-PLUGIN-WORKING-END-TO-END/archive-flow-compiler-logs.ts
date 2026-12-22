import {constants} from "node:fs";
import {copyFile,lstat,mkdir,readFile,realpath,unlink} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";

const [runRoot,archive] = process.argv.slice(2);
if (!runRoot || !archive || !archive.endsWith("/🗑️generated/guest-logs")) throw Error("Exact compiler and ticket archive directories are required");
const jobs = ["wxaCjE4","w2duCVJ","wV8yrAb"];
await mkdir(archive,{recursive:true});
for (const job of jobs) {
 const run = join(runRoot,job);
 if (await realpath(run) !== run) throw Error(`Unexpected compiler run path for ${job}`);
 const report = await readFile(join(run,"r","report.md"),"utf8");
 if (!report.startsWith(`# Native build ${job}\n`)) throw Error(`Completed compiler report required for ${job}`);
 for (const name of ["cargo-prototype-00-lean.jsonl","cargo-prototype-00-lean.log"]) {
  const file = join(run,"l",name), destination = join(archive,`${job}-${name}`);
  const before = await lstat(file);
  if (!before.isFile() || before.nlink !== 1 || Date.now()-before.mtimeMs < 120000) throw Error(`Idle private diagnostic file required for ${job}`);
  await copyFile(file,destination,constants.COPYFILE_EXCL);
  const digest = async (path:string) => createHash("sha256").update(await readFile(path)).digest("hex");
  const [sourceDigest,archiveDigest,after] = await Promise.all([digest(file),digest(destination),lstat(file)]);
  if (sourceDigest !== archiveDigest || before.ino !== after.ino || before.mtimeMs !== after.mtimeMs || before.size !== after.size) throw Error(`Compiler diagnostic changed while archiving ${job}`);
  await unlink(file);
  console.log(`${job} ${name} ${before.size} bytes archived`);
 }
}
