/** 🚦️ Observes process existence without treating an unexpected probe failure as disappearance. */
export function processPidLivenessV1(pid: number): "present" | "absent" | "unknown" {
  try {
    process.kill(pid, 0);
    return "present";
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "EPERM") return "present";
    if (code === "ESRCH") return "absent";
    return "unknown";
  }
}

/** 🫀️ Whether a pid exists in the process table, including zombies and permission-restricted processes. Persisted holders still require `processHolderAliveV1`.
 * @see ../🧪️tests/🔒️law/🟦️.ts */
export function processPidExistsV1(pid: number): boolean {
  return processPidLivenessV1(pid) === "present";
}
