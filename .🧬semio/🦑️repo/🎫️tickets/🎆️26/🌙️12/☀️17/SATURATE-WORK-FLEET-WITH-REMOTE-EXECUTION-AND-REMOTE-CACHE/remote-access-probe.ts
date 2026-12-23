import { execFileSync } from "node:child_process";
import { hostname } from "node:os";
import { test } from "bun:test";

/** 🩻️ Read-only look at the ways into this machine: links, listeners, RustDesk, screen sharing and power settings. */
const look = (command: string, args: string[]): string => {
  try {
    return execFileSync(command, args, { encoding: "utf8", timeout: 20000, stdio: ["ignore", "pipe", "pipe"] }).trim();
  } catch (error) {
    return `failed: ${(error as Error).message.split("\n")[0]}`;
  }
};

test("remote access facts", () => {
  const ports = look("netstat", ["-an", "-p", "tcp"]).split("\n").filter((line) => line.includes("LISTEN"));
  console.log(`REMOTE-ACCESS-FACTS ${JSON.stringify({
    host: hostname(),
    hardwarePorts: look("networksetup", ["-listallhardwareports"]),
    services: look("networksetup", ["-listnetworkserviceorder"]),
    interfaces: look("ifconfig", ["-a"]).split(/\n(?=\S)/).filter((block) => /^en\d/.test(block)),
    processes: look("ps", ["-axo", "pid,user,etime,pcpu,command"]).split("\n").filter((line) => /rustdesk|screensharingd|sshd|mesh\.(sh|mjs)|gate-closure|UserNotificationCenter|tccd/i.test(line) && !/remote-access-probe/.test(line)),
    rustdeskApp: look("ls", ["-d", "/Applications/RustDesk.app"]),
    rustdeskVersion: look("defaults", ["read", "/Applications/RustDesk.app/Contents/Info", "CFBundleShortVersionString"]),
    rustdeskId: look("/Applications/RustDesk.app/Contents/MacOS/RustDesk", ["--get-id"]),
    launchd: look("launchctl", ["list"]).split("\n").filter((line) => /rustdesk|screensharing/i.test(line)),
    plists: [look("ls", ["/Library/LaunchDaemons"]), look("ls", ["/Library/LaunchAgents"])].join("\n").split("\n").filter((line) => /rustdesk/i.test(line)),
    ports: ports.filter((line) => /\.(22|5900|21115|21116|21117|21118|21119)\s/.test(line)),
    power: look("pmset", ["-g"]),
    console: look("stat", ["-f", "%Su", "/dev/console"]),
  })}`);
});
