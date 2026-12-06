#!/usr/bin/env repo
import { resolve } from "node:path";
import { writeFileSync } from "node:fs";
import { captureCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { strictSnapshotLockSettlerV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
const root = resolve(import.meta.dir, "../../../../../../..");
const snapshot = await captureCheckoutSnapshotV1({ workspace: root, step: "norm-release-cohort", settle: strictSnapshotLockSettlerV1, onEvent: text => console.log(text) });
writeFileSync(process.argv[2]!, snapshot.root);
console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest, files: snapshot.files, bytes: snapshot.bytes, reused: snapshot.reused }));
