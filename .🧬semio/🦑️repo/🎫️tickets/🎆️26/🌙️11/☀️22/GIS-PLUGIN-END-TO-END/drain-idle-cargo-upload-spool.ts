import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [launcher, uploader, spool, directory] = process.argv.slice(2);
const load = (owner: string) => import(pathToFileURL(resolve(owner)).href);
const { fleetRemoteEnvironmentV1 } = await load(launcher);
const { drainUploadsV1 } = await load(uploader);
const { spoolLengthV1 } = await load(spool);
const remote = fleetRemoteEnvironmentV1(process.env, process.cwd());
const freeBytes = () => {
  const volume = statfsSync(directory);
  return volume.bavail * volume.bsize;
};
if (remote.SEMIO_REMOTE_CACHE_ENDPOINT === undefined) {
  console.log(JSON.stringify({ result: "no-remote-cache", queued: spoolLengthV1(directory), freeBytes: freeBytes() }));
} else {
  const before = { queued: spoolLengthV1(directory), freeBytes: freeBytes() };
  const result = await drainUploadsV1(directory, { ...process.env, ...remote }, {
    idleMilliseconds: 0,
    signal: AbortSignal.timeout(20_000),
  });
  console.log(JSON.stringify({ before, after: { queued: spoolLengthV1(directory), freeBytes: freeBytes() }, result }));
}
