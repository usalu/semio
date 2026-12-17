import {afterEach, expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, renameSync, rmSync, utimesSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sealedDriftSessionV1, sealedListingDigestV1, sealedManagerStampedFilesV1, sealedTreeDriftV1, type SealedTreeV1} from "../../🟦️.ts";
import {testPolicyV1} from "../🧫️fixtures/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

let root: string | undefined;
afterEach(() => {
 if (root) rmSync(root, {force:true, recursive:true});
 root = undefined;
});

test("observation reuse validates fresh physical identities against each receipt", () => {
 const workspace = root = mkdtempSync(join(tmpdir(), "seal-drift-"));
 const file = join(workspace, fixture.file);
 const extra = join(workspace, fixture.added);
 mkdirSync(join(workspace, fixture.listing));
 writeFileSync(file, fixture.original);
 const hash = (text: string) => createHash("sha256").update(text).digest("hex");
 const tree: SealedTreeV1 = {
  files:[[fixture.file, hash(fixture.original), "obsolete"]],
  directories:[], listings:[[fixture.listing, sealedListingDigestV1([["unit.ts","f"]])]], absent:sealedManagerStampedFilesV1(testPolicyV1,{})
 };
 const alternate: SealedTreeV1 = {...tree, files:[[fixture.file, hash(fixture.edited), "obsolete"]]};
 for (const step of fixture.cases) {
  switch (step.operation) {
   case "touch": utimesSync(file, new Date(1), new Date(1)); break;
   case "edit": writeFileSync(file, fixture.edited); break;
   case "restore": writeFileSync(file, fixture.original); break;
   case "add": writeFileSync(extra, ""); break;
   case "remove": rmSync(extra); break;
   case "replace": writeFileSync(extra, fixture.edited); renameSync(extra, file); break;
  }
  const session = sealedDriftSessionV1();
  expect(sealedTreeDriftV1(workspace, tree, testPolicyV1, {}, session).changed).toEqual(step.changed);
  expect(sealedTreeDriftV1(workspace, tree, testPolicyV1, {}).changed).toEqual(step.changed);
  const completed = [session.stats.size, session.hashes.size, session.listings.size];
  expect(sealedTreeDriftV1(workspace, tree, testPolicyV1, {}, session).changed).toEqual(step.changed);
  expect([session.stats.size, session.hashes.size, session.listings.size]).toEqual(completed);
  if (step.operation === "edit" || step.operation === "replace") {
   expect(sealedTreeDriftV1(workspace, alternate, testPolicyV1, {}, session).fresh).toBe(true);
  }
 }
});
