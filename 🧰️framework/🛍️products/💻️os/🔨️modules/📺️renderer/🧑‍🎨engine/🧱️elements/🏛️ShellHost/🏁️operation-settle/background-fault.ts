/** 🌱️ An overtaken job leaves no applied mutation and will run on the next document revision. */
export function backgroundWorkOvertakenV1(code: string): boolean {
  return code === "interactive-job.stale";
}
