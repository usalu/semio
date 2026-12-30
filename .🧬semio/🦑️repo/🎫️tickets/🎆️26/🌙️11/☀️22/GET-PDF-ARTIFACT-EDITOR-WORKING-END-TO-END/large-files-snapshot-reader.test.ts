/** 🧪️ Runs the snapshot reader transcripts on their own. */
import { test } from "bun:test";
import { verifySnapshotPackReader } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🧪️tests/🟦️.ts";
test("snapshot reader transcripts", verifySnapshotPackReader);
import { verifyLinkedReadLedger, verifyLinkedSnapshotBlob } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🔗️linked-read/🧪️tests/🟦️.ts";
test("linked read ledger", verifyLinkedReadLedger);
test("linked snapshot blob", verifyLinkedSnapshotBlob);
