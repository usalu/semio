/** 🧾️ Accepts only an exact Rust test name or its final qualified component. */
export function nativeTestPassed(log, test) {
 return log.split("\n").some(line => {
  const match = /^test (\S+) \.\.\. ok\s*$/u.exec(line);
  return match !== null && (match[1] === test || match[1].endsWith("::" + test));
 });
}

/** 🗂️ Reads a verdict only from its selected native workspace log. */
export function nativeGatePassed(logs, gate, test) {
 if (!Object.hasOwn(logs, gate)) throw new Error("Native gate log is missing");
 return nativeTestPassed(logs[gate], test);
}
