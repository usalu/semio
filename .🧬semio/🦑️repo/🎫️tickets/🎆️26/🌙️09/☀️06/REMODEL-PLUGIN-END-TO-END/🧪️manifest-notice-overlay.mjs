/** 🧪️ Checks the sealed-source patch is exactly one guarded manifest hunk. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { manifestNoticeOverlay, beforeSha256, afterSha256 } from "./📜️manifest-notice-overlay.mjs";
const [file] = process.argv.slice(2);
assert(file && process.argv.length === 3, "supply exact original generated worker");
const source = await readFile(file, "utf8"), result = manifestNoticeOverlay(source);
const hash = text => createHash("sha256").update(text).digest("hex");
assert.equal(hash(source), beforeSha256);
assert.equal(hash(result), afterSha256);
const prefix = "const files = await interruptible(manifest, controller.signal)";
const start = source.indexOf(prefix), end = source.indexOf(";",start)+1;
const newStart = result.indexOf(prefix), newEnd = result.indexOf("\n        if (!files)",newStart);
assert(start >= 0 && end > start && newStart === start && newEnd > newStart);
assert.equal(source.slice(0,start),result.slice(0,newStart));
assert.equal(source.slice(end),result.slice(newEnd));
assert.throws(()=>manifestNoticeOverlay(source+" "),/baseline or manifest anchor mismatch/);
