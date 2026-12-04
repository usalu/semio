/** 🎮️ Runs one isolated strict live Draw server under a session owned by this controller. */
const port = "16065";
const root = process.cwd();
const agent = `draw-strict-live-retry-${process.pid}`;
const baseEnv: NodeJS.ProcessEnv = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_CMD_BUDGET_MS: "21600000", SEMIO_BUILD_BUDGET_MS: "21600000", SEMIO_VITE_HMR: "0", S_OS_PORT: port };
delete baseEnv.SEMIO_DEV_STALE_COMPONENT_POLICY;

const probe = await fetch(`http://127.0.0.1:${port}/`, { signal: AbortSignal.timeout(3000) }).then(
  () => "occupied",
  error => error.code as string,
);
if (probe !== "ECONNREFUSED" && probe !== "ConnectionRefused") throw Error(`The isolated Draw port is not available: ${probe}`);

const sessionCommand = Bun.spawnSync(["repo", "session", "open", `--agent=${agent}`, "--client=codex", `--owner-pid=${process.pid}`, "--json"], { env: baseEnv });
if (sessionCommand.exitCode !== 0) throw Error(`Session open exited ${sessionCommand.exitCode}`);
const session = JSON.parse(new TextDecoder().decode(sessionCommand.stdout));
const address: string = session.environment.SEMIO_AGENT_SESSION;
const sessionId = address.split(".").at(-1);
if (!sessionId || !/^[a-z0-9]+$/u.test(sessionId)) throw Error("Session open did not issue a valid address");
const env = { ...baseEnv, SEMIO_AGENT_SESSION: address };
console.log(JSON.stringify({ controller: process.pid, agent, session: sessionId, port, acceptance: "strict-live" }));

try {
  const command = Bun.spawn(["repo", "capacity", "run", "--memory=4096", "--cpu=1", "--jobs=1", "--", "repo", "./📜️script.ts", "dev", "playground", "draw", "react", "prototype"], { cwd: root, env, stdout: "inherit", stderr: "inherit" });
  const stop = () => command.kill("SIGTERM");
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  console.log(JSON.stringify({ managedChild: command.pid }));
  const exit = await command.exited;
  console.log(JSON.stringify({ exit, signal: command.signalCode, session: sessionId }));
  process.exitCode = exit;
} finally {
  const close = Bun.spawnSync(["repo", "session", "close", sessionId, "--force", "--json"], { env: baseEnv });
  console.log(JSON.stringify({ session: sessionId, closeExit: close.exitCode }));
  if (close.exitCode !== 0 && !process.exitCode) process.exitCode = close.exitCode;
}
