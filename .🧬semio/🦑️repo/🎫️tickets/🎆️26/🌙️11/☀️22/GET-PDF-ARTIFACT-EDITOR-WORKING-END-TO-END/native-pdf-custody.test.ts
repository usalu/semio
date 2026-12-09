import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { copyObservedPdf, pdfPackages, expectedProfileSelectors, captureNativePdf } from "./native-pdf-custody.ts";
import digestVectors from "./native-pdf-digests.json";

const generated = join(import.meta.dir, "🗑️generated");
test("held native capture accepts only exact prototype components and rejects tampering", async () => {
 mkdirSync(generated, { recursive: true });
 const temp = mkdtempSync(join(generated, "native-custody-test-"));
 try {
  const root = join(temp, "workspace"), target = join(temp, "lane", "target"), output = join(temp, "out"), manifest = join(root, "🌎️hub", "Cargo.toml");
  const paths = pdfPackages.map(name => join(target, "wasm32-wasip2", "debug", `${name.replaceAll("-", "_")}.wasm`));
  for (const [i, path] of paths.entries()) { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, digestVectors[i]!.payload); }
  const units = pdfPackages.map((name, i) => ({ message: { package_id: `path+file:///hub#${name}@0.1.0`, target: { name: name.replaceAll("-", "_"), kind: ["cdylib"] }, profile: { test: false } }, artifacts: [{ path: paths[i], sha256: digestVectors[i]!.sha256 }] }));
  const args = ["build", "--manifest-path", manifest, ...pdfPackages.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "dev", "--message-format=json-render-diagnostics", ...(await expectedProfileSelectors()).flatMap(selector => ["--config", selector])];
  const observation = { status: 0, cancelled: false, manifest, command: "build", args, units };
  const copied = await copyObservedPdf(observation as never, root, target, output);
  expect(copied.map(row => row.sha256)).toEqual(digestVectors.map(row => row.sha256));
  expect(readFileSync(join(output, copied[0]!.name))).toEqual(readFileSync(paths[0]!));
  await expect(copyObservedPdf({ ...observation, status: 1 } as never, root, target, output)).rejects.toThrow();
  await expect(copyObservedPdf({ ...observation, args: args.map(arg => arg === "dev" ? "release" : arg) } as never, root, target, output)).rejects.toThrow();
  await expect(copyObservedPdf({ ...observation, args: args.filter(arg => !arg.startsWith("profile.dev.opt-level=")) } as never, root, target, output)).rejects.toThrow();
  writeFileSync(paths[0]!, "tampered");
  await expect(copyObservedPdf(observation as never, root, target, output)).rejects.toThrow();
 } finally { rmSync(temp, { recursive: true, force: true }); }
});

test("spawn failure removes partial custody", async () => {
 mkdirSync(generated, { recursive: true });
 const temp = mkdtempSync(join(generated, "native-custody-failure-"));
 try {
  await expect(captureNativePdf(temp, temp, join(temp, "missing-repo"))).rejects.toThrow();
  expect(readdirSync(temp)).toEqual([]);
 } finally { rmSync(temp, { recursive: true, force: true }); }
});

test("held child closes before the completed custody receipt is published", async () => {
 const { spawn } = await import("node:child_process");
 const { encodeCargoProvenanceV1 } = await import("@semio-tech/process/native-receipt");
 mkdirSync(generated, { recursive: true });
 const temp = mkdtempSync(join(generated, "native-custody-lifecycle-"));
 try {
  const target = join(temp, "lane", "target"), manifest = join(temp, "🌎️hub", "Cargo.toml");
  const paths = pdfPackages.map(name => join(target, "wasm32-wasip2", "debug", `${name.replaceAll("-", "_")}.wasm`));
  for (const [i, path] of paths.entries()) { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, digestVectors[i]!.payload); }
  const digest = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
  const args = ["build", "--manifest-path", manifest, ...pdfPackages.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "dev", "--message-format=json-render-diagnostics", ...(await expectedProfileSelectors()).flatMap(selector => ["--config", selector])];
  const units = pdfPackages.map((name, i) => ({ message: { package_id: `path+file:///hub#${name}@0.1.0`, target: { name: name.replaceAll("-", "_"), kind: ["cdylib"] }, profile: { test: false } }, observedAtMs: 1, depInfo: [], inputs: [], artifacts: [{ path: paths[i]!, sha256: digestVectors[i]!.sha256 }] }));
  const observation = { version: 1 as const, manifest, cwd: temp, command: "build", args, buildDirectory: target, builtAtMs: 1, status: 0, cancelled: false, units, buildScripts: [], observedAtMs: 1, invocationInputs: [], buildResources: [], compilerResourceRoot: null, compilerResources: [] };
  const receipt = await encodeCargoProvenanceV1(observation);
  expect(paths.map(digest)).toEqual(digestVectors.map(row => row.sha256));
  const receiptHash = createHash("sha256").update(receipt).digest("hex");
  const script = `const fs=require('node:fs');const p=require('node:path');const x=JSON.parse(process.argv[1]);fs.writeFileSync(x.capture+'.receipt.json',x.receipt);fs.writeFileSync(x.capture,JSON.stringify({schema:'semio.cargo.capture/v1',version:1,command:x.args,exit:{status:0,signal:null},receipt:{path:x.capture+'.receipt.json',sha256:x.hash}}));console.log(JSON.stringify({reason:'semio-cargo-held',version:1,status:0,lane:'test',target:x.target,capture:x.capture}));process.stdin.resume();process.stdin.on('end',()=>{if(fs.existsSync(p.join(p.dirname(x.capture),'receipt.json')))process.exit(3);fs.writeFileSync(x.marker,'closed');});`;
  const marker = join(temp, "closed");
  const launch = (_command: string, command: string[], cwd: string) => {
   const capture = command.find(arg => arg.startsWith("--capture="))!.slice(10);
   return spawn(process.execPath, ["-e", script, JSON.stringify({ capture, receipt, hash: receiptHash, args, target, marker })], { cwd, stdio: ["pipe", "pipe", "inherit"] });
  };
  const result = await captureNativePdf(temp, temp, "unused", launch);
  expect(readFileSync(marker, "utf8")).toBe("closed");
  const saved = JSON.parse(readFileSync(result, "utf8"));
  expect(saved.observationSha256).toBe(receiptHash);
  expect(saved.sourceCut).toBe("not-established");
  expect(saved.files).toHaveLength(4);
  const before = readdirSync(temp).sort();
  const failLaunch = (_command: string, command: string[], cwd: string) => {
   const capture = command.find(arg => arg.startsWith("--capture="))!.slice(10);
   const failing = script.replace("fs.writeFileSync(x.marker,'closed');", "process.exit(4);");
   return spawn(process.execPath, ["-e", failing, JSON.stringify({ capture, receipt, hash: receiptHash, args, target, marker })], { cwd, stdio: ["pipe", "pipe", "inherit"] });
  };
  await expect(captureNativePdf(temp, temp, "unused", failLaunch)).rejects.toThrow("did not exit cleanly");
  expect(readdirSync(temp).sort()).toEqual(before);
 } finally { rmSync(temp, { recursive: true, force: true }); }
});

test("connected custody admits the six exact components and rejects the four-only roster", async () => {
 const { connectedPackages } = await import("./native-pdf-custody.ts");
 const { retainedPdfCustody, validatePdfCustody, pdfCustodyNames } = await import("./pdf-custody.ts");
 mkdirSync(generated, { recursive: true });
 const temp = mkdtempSync(join(generated, "native-connected-custody-"));
 try {
  const target = join(temp, "lane", "target"), output = join(temp, "out"), manifest = join(temp, "🌎️hub", "Cargo.toml");
  const paths = connectedPackages.map(name => join(target, "wasm32-wasip2", "debug", `${name.replaceAll("-", "_")}.wasm`));
  for (const [i, path] of paths.entries()) { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, digestVectors[i % digestVectors.length]!.payload); }
  const units = connectedPackages.map((name, i) => ({ message: { package_id: `path+file:///hub#${name}@0.1.0`, target: { name: name.replaceAll("-", "_"), kind: ["cdylib"] }, profile: { test: false } }, artifacts: [{ path: paths[i], sha256: digestVectors[i % digestVectors.length]!.sha256 }] }));
  const args = ["build", "--manifest-path", manifest, ...connectedPackages.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "dev", ...(await expectedProfileSelectors("connected")).flatMap(selector => ["--config", selector])];
  const observation = { status: 0, cancelled: false, manifest, command: "build", args, units };
  const { spawn } = await import("node:child_process");
  const { encodeCargoProvenanceV1 } = await import("@semio-tech/process/native-receipt");
  const completeUnits = units.map(unit => ({ ...unit, observedAtMs: 1, depInfo: [], inputs: [], artifacts: unit.artifacts.map(artifact => ({ ...artifact, path: artifact.path! })) }));
  const receipt = await encodeCargoProvenanceV1({ version: 1, manifest, cwd: temp, command: "build", args, buildDirectory: target, builtAtMs: 1, status: 0, cancelled: false, units: completeUnits, buildScripts: [], observedAtMs: 1, invocationInputs: [], buildResources: [], compilerResourceRoot: null, compilerResources: [] });
  const receiptHash = createHash("sha256").update(receipt).digest("hex");
  const script = `const fs=require('node:fs');const p=require('node:path');const x=JSON.parse(process.argv[1]);fs.writeFileSync(x.capture+'.receipt.json',x.receipt);fs.writeFileSync(x.capture,JSON.stringify({schema:'semio.cargo.capture/v1',version:1,command:x.args,exit:{status:0,signal:null},receipt:{path:x.capture+'.receipt.json',sha256:x.hash}}));console.log(JSON.stringify({reason:'semio-cargo-held',version:1,status:0,lane:'test',target:x.target,capture:x.capture}));process.stdin.resume();process.stdin.on('end',()=>{if(fs.existsSync(p.join(p.dirname(x.capture),'receipt.json')))process.exit(3);});`;
  const launch = (_command: string, command: string[], cwd: string) => {
   expect(command.filter((_, index) => command[index - 1] === "-p")).toEqual(connectedPackages);
   const capture = command.find(arg => arg.startsWith("--capture="))!.slice(10);
   return spawn(process.execPath, ["-e", script, JSON.stringify({ capture, receipt, hash: receiptHash, args, target })], { cwd, stdio: ["pipe", "pipe", "inherit"] });
  };
  const receiptPath = await captureNativePdf(temp, temp, "unused", launch, "connected");
  const heldReceipt = JSON.parse(readFileSync(receiptPath, "utf8"));
  expect(validatePdfCustody(heldReceipt).map(row => row.name)).toEqual(pdfCustodyNames);
  expect(heldReceipt.sourceCut).toBe("not-established");
  const copied = await copyObservedPdf(observation as never, temp, target, output, "connected");
  expect(copied.map(row => row.name)).toEqual(pdfCustodyNames);
  expect(copied.map(row => row.sha256)).toEqual(connectedPackages.map((_, i) => digestVectors[i % digestVectors.length]!.sha256));
  expect(validatePdfCustody(retainedPdfCustody(output, "a".repeat(64), copied))).toEqual(copied);
  await expect(copyObservedPdf(observation as never, temp, target, output)).rejects.toThrow();
  await expect(copyObservedPdf({ ...observation, units: units.slice(0, 5) } as never, temp, target, output, "connected")).rejects.toThrow();
  const mismatched = args.filter((arg, i) => !(arg === "-p" && args[i + 1] === connectedPackages[5]) && !(args[i - 1] === "-p" && arg === connectedPackages[5]));
  await expect(copyObservedPdf({ ...observation, args: mismatched } as never, temp, target, output, "connected")).rejects.toThrow();
 } finally { rmSync(temp, { recursive: true, force: true }); }
});

test("prerequisites custody requires exactly independently hashed Space and Stdio", async () => {
 const { prerequisitePackages } = await import("./native-pdf-custody.ts");
 const { retainedPdfCustody, validatePdfCustody, validatePrerequisiteCustody } = await import("./pdf-custody.ts");
 mkdirSync(generated, { recursive: true });
 const temp = mkdtempSync(join(generated, "native-prerequisites-"));
 try {
  const target = join(temp, "lane", "target"), output = join(temp, "out"), manifest = join(temp, "🌎️hub", "Cargo.toml");
  const names = ["semio-hub-space-component", "semio-hub-stdio-component"];
  expect(prerequisitePackages).toEqual(names);
  const paths = names.map(name => join(target, "wasm32-wasip2", "debug", `${name.replaceAll("-", "_")}.wasm`));
  for (const [i, path] of paths.entries()) { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, digestVectors[i]!.payload); }
  const units = names.map((name, i) => ({ message: { package_id: `path+file:///hub#${name}@0.1.0`, target: { name: name.replaceAll("-", "_"), kind: ["cdylib"] }, profile: { test: false } }, artifacts: [{ path: paths[i], sha256: digestVectors[i]!.sha256 }] }));
  const args = ["build", "--manifest-path", manifest, ...names.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "dev", ...(await expectedProfileSelectors("prerequisites")).flatMap(selector => ["--config", selector])];
  const observation = { status: 0, cancelled: false, manifest, command: "build", args, units };
  const files = await copyObservedPdf(observation as never, temp, target, output, "prerequisites");
  expect(files.map(file => file.sha256)).toEqual(digestVectors.slice(0, 2).map(row => row.sha256));
  const receipt = retainedPdfCustody(output, "a".repeat(64), files);
  expect(validatePrerequisiteCustody(receipt)).toEqual(files);
  expect(() => validatePdfCustody(receipt)).toThrow();
  expect(() => validatePrerequisiteCustody({ ...receipt, files: [files[0], files[0]] })).toThrow();
  const { spawn } = await import("node:child_process");
  const { encodeCargoProvenanceV1 } = await import("@semio-tech/process/native-receipt");
  const completeUnits = units.map(unit => ({ ...unit, observedAtMs: 1, depInfo: [], inputs: [], artifacts: unit.artifacts.map(artifact => ({ ...artifact, path: artifact.path! })) }));
  const encoded = await encodeCargoProvenanceV1({ version: 1, manifest, cwd: temp, command: "build", args, buildDirectory: target, builtAtMs: 1, status: 0, cancelled: false, units: completeUnits, buildScripts: [], observedAtMs: 1, invocationInputs: [], buildResources: [], compilerResourceRoot: null, compilerResources: [] });
  const hash = createHash("sha256").update(encoded).digest("hex");
  const script = `const fs=require('node:fs');const p=require('node:path');const x=JSON.parse(process.argv[1]);fs.writeFileSync(x.capture+'.receipt.json',x.receipt);fs.writeFileSync(x.capture,JSON.stringify({schema:'semio.cargo.capture/v1',version:1,command:x.args,exit:{status:0,signal:null},receipt:{path:x.capture+'.receipt.json',sha256:x.hash}}));console.log(JSON.stringify({reason:'semio-cargo-held',version:1,status:0,lane:'test',target:x.target,capture:x.capture}));process.stdin.resume();process.stdin.on('end',()=>{if(fs.existsSync(p.join(p.dirname(x.capture),'receipt.json')))process.exit(3);});`;
  const launch = (_command: string, command: string[], cwd: string) => {
   expect(command.filter((_, index) => command[index - 1] === "-p")).toEqual(names);
   const capture = command.find(arg => arg.startsWith("--capture="))!.slice(10);
   return spawn(process.execPath, ["-e", script, JSON.stringify({ capture, receipt: encoded, hash, args, target })], { cwd, stdio: ["pipe", "pipe", "inherit"] });
  };
  const saved = JSON.parse(readFileSync(await captureNativePdf(temp, temp, "unused", launch, "prerequisites"), "utf8"));
  expect(validatePrerequisiteCustody(saved)).toEqual(files);
  expect(saved.sourceCut).toBe("not-established");
  await expect(copyObservedPdf({ ...observation, units: units.slice(0, 1) } as never, temp, target, output, "prerequisites")).rejects.toThrow();
  writeFileSync(paths[0]!, "tampered");
  await expect(copyObservedPdf(observation as never, temp, target, output, "prerequisites")).rejects.toThrow();
 } finally { rmSync(temp, { recursive: true, force: true }); }
});

test("provider capture selects exact prerequisite roster without changing default or authority check", async () => {
 const { providerCaptureSelection } = await import("./pdf-custody.ts");
 const full = providerCaptureSelection([]), selected = providerCaptureSelection(["--prerequisites"]);
 expect(full.packages).toEqual(["stdio-pdf", "stdio-pdf-1-4", "stdio-pdf-1-7-editors", "stdio-pdf-1-7-viewers", "space", "stdio"].map(name => `semio-hub-${name}-component`));
 expect(selected.packages).toEqual(["semio-hub-space-component", "semio-hub-stdio-component"]);
 expect(providerCaptureSelection(["check-authority"]).checkAuthority).toBe(true);
 expect(() => providerCaptureSelection(["--prerequisites", "check-authority"])).toThrow();
 expect(() => providerCaptureSelection(["--unexpected"])).toThrow();
 const source = readFileSync(join(import.meta.dir, "capture-pdf-wasm.ts"), "utf8");
 expect(source).toContain("providerCaptureSelection(process.argv.slice(2))");
 expect(source).toContain("validatePrerequisiteCustody(completed)");
 expect(source).toContain("withCapturedCargoArtifactsTaskV1(capture");
});
