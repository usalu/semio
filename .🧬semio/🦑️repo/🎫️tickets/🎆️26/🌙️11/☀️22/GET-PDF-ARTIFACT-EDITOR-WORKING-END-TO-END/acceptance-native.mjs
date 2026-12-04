const notice = line => /^\[(?:cargo:test|repository:command)\] still running after \d+ s$/u.test(line)
 || /^\[repo\] still working after \d+ s; last phase started: [\w.-]+$/u.test(line)
 || /^Waiting in the scheduler writer queue, position \d+; (?:no holder record available|last recorded holder pid \d+ \(heartbeat\), record age \d+s)$/u.test(line);

/** 🧾️ Accepts only a selected serial test and its uninterrupted successful outcome. */
export function nativeTestPassed(log, test) {
 let pending = false;
 for (const raw of log.split("\n")) {
  const line = raw.replace(/\r$/u, "");
  const start = /^test (\S+) \.\.\. (.*)$/u.exec(line);
  if (start) {
   const selected = start[1] === test || start[1].endsWith("::" + test);
   if (selected && start[2] === "ok") return true;
   pending = selected && (start[2] === "" || notice(start[2]));
  } else if (pending && line === "ok") return true;
  else if (!pending || !notice(line)) pending = false;
 }
 return false;
}

/** 🗂️ Reads a verdict only from its selected native workspace log. */
export function nativeGatePassed(logs, gate, test) {
 if (!Object.hasOwn(logs, gate)) throw new Error("Native gate log is missing");
 return nativeTestPassed(logs[gate], test);
}
