import { mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";

export type FirefoxCommand = <T>(method: string, params?: Record<string, unknown>, timeout?: number) => Promise<T>;

interface NativeFirefox {
  command: FirefoxCommand;
  socket: WebSocket;
  version: string;
}

/** 🧭️ Resolves the system installation used when no Firefox executable is supplied. */
export function installedFirefoxExecutableV1(): string {
  const available = Bun.which("firefox");
  if (available) return available;
  if (process.platform === "darwin") return "/Applications/Firefox.app/Contents/MacOS/firefox";
  if (process.platform === "win32") return join(process.env.ProgramFiles ?? "C:\\Program Files", "Mozilla Firefox", "firefox.exe");
  return "firefox";
}

function beforeFirefoxDeadline<T>(promise: Promise<T>, delay: number, message: string): Promise<T> {
  const expiry = Promise.withResolvers<T>();
  const timer = setTimeout(() => expiry.reject(new Error(message)), delay);
  return Promise.race([promise, expiry.promise]).finally(() => clearTimeout(timer));
}

/** 🦊️ Runs an isolated installed Firefox session via its local WebDriver endpoint. */
export async function withNativeFirefoxV1<T>(profileRoot: string, executable: string, use: (browser: NativeFirefox) => Promise<T>): Promise<T> {
  const profile = await mkdtemp(join(profileRoot, "firefox-local-"));
  const child = Bun.spawn([executable, "--headless", "-no-remote", "-profile", profile, "--remote-debugging-port", "0", "about:blank"],
    {stdout:"ignore",stderr:"pipe"});
  let browser: WebSocket | undefined;
  try {
    const { promise: endpointPromise, resolve: found, reject: ended } = Promise.withResolvers<string>();
    const drain = async () => {
      const decoder = new TextDecoder();
      let pending = "";
      for await (const bytes of child.stderr) {
        pending += decoder.decode(bytes, {stream:true});
        const match = /WebDriver BiDi listening on (ws:\/\/127\.0\.0\.1:[0-9]+)/u.exec(pending);
        if (match) found(new URL("/session", match[1]).href);
        pending = pending.slice(-4096);
      }
      ended(new Error("Firefox did not announce a local WebDriver session"));
    };
    void drain().catch(ended);
    const endpoint = await beforeFirefoxDeadline(endpointPromise, 15_000, "Firefox startup timed out");
    const socket = browser = new WebSocket(endpoint);
    await new Promise<void>((ready, reject) => {
      const timer = setTimeout(() => reject(new Error("Firefox WebDriver connection timed out")), 5000);
      socket.addEventListener("open", () => { clearTimeout(timer); ready(); }, {once:true});
      socket.addEventListener("error", () => { clearTimeout(timer); reject(new Error("Firefox WebDriver connection failed")); }, {once:true});
    });
    let nextId = 0;
    const command: FirefoxCommand = <T>(method: string, params: Record<string, unknown> = {}, timeout = 8_000) => new Promise<T>((done, reject) => {
      const id = ++nextId;
      const cleanup = () => { clearTimeout(timer); socket.removeEventListener("message", accept); };
      const timer = setTimeout(() => { cleanup(); reject(new Error(method + " timed out")); }, timeout);
      const accept = (event: MessageEvent) => {
        const answer = JSON.parse(String(event.data));
        if (answer.id !== id) return;
        cleanup();
        if (answer.type === "success") done(answer.result);
        else reject(new Error(method + ": " + answer.message));
      };
      socket.addEventListener("message", accept);
      socket.send(JSON.stringify({ id, method, params }));
    });
    const session = await command<{capabilities:{browserVersion:string}}>("session.new", {capabilities:{alwaysMatch:{}}});
    try { return await use({command, socket, version: session.capabilities.browserVersion}); }
    finally { await command("session.end").catch(() => undefined); }
  } finally {
    browser?.close();
    child.kill();
    if (await beforeFirefoxDeadline(child.exited, 2000, "Firefox shutdown timed out").catch(() => null) === null) child.kill(9);
    await child.exited;
    await rm(profile,{recursive:true,force:true});
  }
}
