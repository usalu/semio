/** 🛰️ The ensure rules of the fleet mesh, byte-compatible with `🦀️.rs` (which the native `repo` binary runs on every machine): whether a machine must start its own mesh enrolment, and which store snapshot is the source of the mesh program. Pure functions over facts; the runtime lives in `🦀️.rs` only, so a machine whose own worktree code is stale still heals its mesh.
 * @see ../🧬️schema/🔣️.json `Policy.ensure`
 * @see ./🧪️tests/🟦️.ts
 */

/** 🚀️ An enabled enrolled checkout may start a worker only when no worker holds its local lock. */
export function meshEnsureLaunchV1(off, machine, busy) { return !off && machine && !busy; }

/** 🔢️ The gate version a `mesh.mjs` text declares; 0 without one. */
export function meshEnsureGateVersionV1(text, policy) {
 const pattern = policy.ensure.gateVersionPattern, at = typeof text === "string" ? text.indexOf(pattern) : -1;
 if (at < 0) return 0;
 const digits = /^\d+/u.exec(text.slice(at + pattern.length));
 return digits === null ? 0 : Number(digits[0]);
}

/** 🚦️ What a machine does about its mesh: `unknown` (no origin or store known), `ready` (sshd listens, the gate program is current and the own roster entry exists), `running` (an enrolment it started is still alive and young), `recent` (it tried less than the interval ago), else `run`. */
export function meshEnsureDecisionV1(facts, policy) {
 const rule = policy.ensure;
 if (facts.machine !== true) return "unknown";
 if (facts.listening === true && facts.roster === true && facts.installedVersion >= policy.gateVersion) return "ready";
 const stamp = facts.stamp, age = stamp === null || stamp === undefined ? -1 : facts.nowMs - stamp.atMs;
 if (age >= 0 && stamp.alive === true && age < rule.runningMilliseconds) return "running";
 if (age >= 0 && age < rule.intervalMilliseconds) return "recent";
 return "run";
}

const underAny = (path, prefixes) => prefixes.some(prefix => path.startsWith(prefix));

/** 🧲️ The digest of the source snapshot: of the candidates (`{digest, createdMs, files: [{path, sealed, actual}]}`, the sealed rows under the required prefixes with the hash read from disk, `null` when the file is absent) the newest in which the program is present, every required prefix has a file, and every file matches its sealed hash; ties by the smaller digest; `null` when none qualifies. */
export function meshEnsurePickV1(candidates, policy) {
 const rule = policy.ensure;
 const sound = candidate => {
  const rows = candidate.files.filter(row => !rule.excluded.some(part => row.path.includes(part)));
  return rows.some(row => row.path === rule.program) && rule.required.every(prefix => rows.some(row => underAny(row.path, [prefix]))) && rows.every(row => row.actual !== null && row.actual === row.sealed);
 };
 const best = candidates.filter(sound).sort((left, right) => right.createdMs - left.createdMs || (left.digest < right.digest ? -1 : left.digest > right.digest ? 1 : 0))[0];
 return best === undefined ? null : best.digest;
}
