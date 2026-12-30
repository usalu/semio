const { closeSync, openSync, readSync } = require("node:fs");
const { isAbsolute, join, relative } = require("node:path");

const idPattern = /^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]{6}): /u;

function candidateBuildId(output) {
  return idPattern.exec(output)?.[1];
}

/** ⏳️ Counts silence from the last new output of the exact active candidate. */
function candidateBuildInactive(startedAt, quietMilliseconds) {
  let lastActivity = startedAt;
  let lastBytes = 0;
  return (now, bytes, exactActiveRun) => {
    if (exactActiveRun && bytes > lastBytes) {
      lastBytes = bytes;
      lastActivity = now;
    }
    return now - lastActivity >= quietMilliseconds;
  };
}

function prefix(file, extent, complete = false) {
  let descriptor;
  try { descriptor = openSync(file, "r"); }
  catch (error) { if (error.code === "ENOENT") return ""; throw error; }
  try {
    const bytes = Buffer.alloc(extent + 1);
    const length = readSync(descriptor, bytes, 0, bytes.length, 0);
    return complete && length > extent ? "" : bytes.toString("utf8", 0, Math.min(length, extent));
  } finally { closeSync(descriptor); }
}

/** 🪪️ Observes only the repository run that owns this launcher and candidate. */
function candidateBuildRun({ stateDirectory, log, release, site }) {
  if (!stateDirectory || !isAbsolute(stateDirectory)) return () => null;
  if (!/^[a-z][a-z0-9-]*$/u.test(release) || !/^[a-z][a-z0-9-]*$/u.test(site)) throw Error("Invalid candidate identity");
  const launcher = join(__dirname, "wait-release-memory.cjs");
  const paths = [launcher, relative(process.cwd(), launcher)].map(path => path.replaceAll("\\", "/"));
  const modes = ["", " --poc", " --poc-lean", " --poc-full", " --poc-carrier"];
  const commands = new Set(paths.flatMap(path =>
    [path, "'" + path + "'", '"' + path + '"'].flatMap(argument =>
      modes.map(mode => "repo tools exec --light node -- " + argument + " " + release + " " + site + mode))));
  let id;
  return () => {
    id ??= candidateBuildId(prefix(log, 96));
    if (!id) return null;
    const record = prefix(join(stateDirectory, "f", "runs", id, "run.json"), 8192, true);
    if (!record) return null;
    let run;
    try { run = JSON.parse(record); }
    catch (error) { if (error instanceof SyntaxError) return null; throw error; }
    if (run?.version !== 1 || run.id !== id || typeof run.command !== "string" || !commands.has(run.command.replaceAll("\\", "/"))) return null;
    if (run.state === "running") return { id, exitCode: null };
    const successful = run.state === "finished" && run.exitCode === 0;
    const failed = run.state === "failed" && Number.isSafeInteger(run.exitCode) && run.exitCode !== 0;
    if ((!successful && !failed) || !Number.isSafeInteger(run.finishedAtMs) || run.finishedAtMs <= 0) return null;
    return { id, exitCode: run.exitCode };
  };
}

module.exports = { candidateBuildRun, candidateBuildId, candidateBuildInactive };
