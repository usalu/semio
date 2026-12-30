import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const root="\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f309}\uFE0FProgramBridge/\u{1f3af}\uFE0Ftargets/\u{1f9ca}\uFE0Fwgpu/\u{1f9f3}\uFE0Fwasm-program-exchange/\u{1f4be}\uFE0Fsave/";
const sink=readFileSync(root+"\u{1f4e4}\uFE0Fsink.rs","utf8"),driver=readFileSync(root+"\u{1f4e5}\uFE0Fdriver.rs","utf8");
assert.match(sink,/\.create_new\(true\)/);assert.match(sink,/self\.written != self\.expected/);assert.match(sink,/self\.file\.sync_all\(\)/);assert.match(sink,/fs::rename\(/);
assert.match(driver,/NativeDownloadSink::create\(path,total\)/);assert.match(driver,/peer\.current\(owner\.app_instance_id\)/);
console.log("Positive current source: exclusive staging, length and sync, owner recheck, rename.");
assert.equal(/let _ = fs::remove_file\(&self\.path\)/.test(sink),false,"RED: failed staging-file removal is silently discarded instead of remaining observable");
