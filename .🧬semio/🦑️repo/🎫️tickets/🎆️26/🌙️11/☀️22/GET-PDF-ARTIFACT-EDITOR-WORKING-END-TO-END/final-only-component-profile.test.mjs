import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { verifyDefaultFinalProfile, verifyFinalOnlyLtoCapture } from "./final-only-component-profile.cjs";

const {cases} = JSON.parse(readFileSync(new URL("./final-only-component-profile-vectors.json", import.meta.url)));
const compiler = ["rustc", "-p", "pdf-component", "--lib", "--target", "wasm32-wasip2"];
const off = ["-C", "lto=off", "-C", "strip=symbols", "-C", "link-arg=--mllvm=-import-instr-limit=0"];
const command = mode => ({
  build: ["build", ...compiler.slice(1)],
  "build-off": ["build", ...compiler.slice(1), "--", ...off],
  off: [...compiler, "--", ...off],
  conflict: [...compiler, "--", ...off, "-Clto=thin"],
  map: [...compiler, "--", "-C", "link-arg=--Map=/fixture/trace.map"],
})[mode];
for (const vector of cases) test(vector.name, () => {
  const unit = {compilerProfile: { lto: vector.thinDependencyProfile ? "thin" : "off" },
    compilerFlags: {thin: [], off, conflict: [...off, "-Clto=thin"]}[vector.unit]};
  const check = () => verifyFinalOnlyLtoCapture(command(vector.request), command(vector.receipt), Array(vector.unitCount).fill(unit));
  if (vector.expected) assert.doesNotThrow(check);
  else assert.throws(check, /final-only LTO/i);
  if (vector.request === "build" || vector.request === "map") assert.doesNotThrow(() => verifyDefaultFinalProfile(command(vector.request)));
  else assert.throws(() => verifyDefaultFinalProfile(command(vector.request)), /unexpected final Rust flags/i);
});
test("a link that lets ThinLTO copy component metadata is refused", () => {
  const bare = [...compiler, "--", "-C", "lto=off"], unit = {compilerProfile: {lto: "thin"}, compilerFlags: ["-C", "lto=off"]};
  assert.throws(() => verifyFinalOnlyLtoCapture(bare, bare, [unit]), /final-only LTO/i);
});
