import { createServer } from "node:http";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { spawn } from "node:child_process";

const [mode, ...rest] = process.argv.slice(2);
const number = (index) => Number(rest[index] ?? 0);
const hold = () => setInterval(() => {}, 1 << 30);
const serve = (port) => createServer((_, response) => response.end("ok")).listen(port, "127.0.0.1", () => console.log(`  Local:   http://localhost:${port}/`));
const lines = () => createInterface({ input: process.stdin, terminal: false });

const modes = {
  print: () => { for (let index = 0; index < number(0); index++) console.log(`child-output-line-${index}`); },
  exit: () => {
    const finish = () => { console.log(`exiting with ${number(0)}`); process.exit(number(0)); };
    if (rest[1] === undefined) return finish();
    console.log(`${rest[1]} ${process.pid}`);
    lines().once("line", finish);
  },
  sleep: () => { console.log("sleeping"); hold(); },
  serve: () => setTimeout(() => serve(number(0)), number(1)),
  late: () => {
    console.log(`waiting for the site http://127.0.0.1:${number(0)}`);
    const wait = setInterval(() => { if (existsSync(rest[1])) { clearInterval(wait); serve(number(0)); } }, 20);
  },
  env: () => { for (const key of Object.keys(process.env).sort()) console.log(`ENV:${key}=${process.env[key]}`); },
  cwd: () => { console.log(`cwd:${process.cwd()}`); console.log(`mark:${process.env.SEMIO_CLIENT_MARK ?? ""}`); },
  echo: () => {
    let count = 0;
    console.log("echo-ready");
    const reader = lines();
    reader.on("line", (line) => { if (line.trim() === "quit") { console.log(`lines:${count}`); process.exit(3); } count++; });
    reader.on("close", () => process.exit(4));
  },
  deaf: () => { console.log("deaf"); process.stdin.pause(); hold(); },
  stubborn: () => {
    process.on("SIGINT", () => {});
    process.on("SIGTERM", () => { console.log("got-term"); process.exit(9); });
    console.log("stubborn");
    hold();
  },
  title: () => { process.stdout.write("\x1b]0;daemon test title\x07titled\r\n"); hold(); },
  alt: () => { process.stdout.write("before\r\n\x1b[?1049h\x1b[2J\x1b[H\x1b[5;10Hfull screen marker"); hold(); },
  tree: () => {
    const grandchild = spawn(process.execPath, [process.argv[1], "sleep"], { stdio: "ignore" });
    console.log(`grandchild ${grandchild.pid}`);
    serve(number(0));
    hold();
  },
};

if (modes[mode] === undefined) throw new Error(`unknown child mode ${mode}`);
modes[mode]();
