import { expect,test } from "bun:test";
import { chmodSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { landBuildOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import { landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { prepareFrozenWorkspaceLockV1 } from "./bim-frozen-lock.ts";
import vectors from "./bim-frozen-overlay-write-vectors.json";

const generated = join(import.meta.dirname,"🗑️generated");
const digest = (text: string) => createHash("sha256").update(text).digest("hex");

test("staged writes replace immutable copied files without affecting their frozen source", async () => {
  mkdirSync(generated,{recursive:true});
  for (const row of vectors) {
    const directory=mkdtempSync(join(generated,"ow-"));
    const root=join(directory,"source"),overlay=join(directory,"overlay"),stage=join(directory,"stage");
    const file="📋️build-owners.json";
    try {
      mkdirSync(root);
      mkdirSync(join(stage,"objects"),{recursive:true});
      const original=join(root,file), before=digest(row.before), after=digest(row.after);
      expect(Bun.SHA256.hash(row.before,"hex")).toBe(before);
      expect(Bun.SHA256.hash(row.after,"hex")).toBe(after);
      writeFileSync(original,row.before);
      chmodSync(original,row.mode);
      writeFileSync(join(stage,"objects",after),row.after);
      writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"frozen-overlay-fixture",lane:"bim-release",title:"Frozen overlay fixture",bases:{[file]:before},objects:{[file]:after},deletes:[]}));
      await landBuildOverlayV1(root,overlay,landChangesetV1(stage));
      const target=join(overlay,file);
      expect(readFileSync(target,"utf8")).toBe(row.after);
      expect(readFileSync(original,"utf8")).toBe(row.before);
      if (process.platform !== "win32") {
        expect(lstatSync(original).mode&0o777).toBe(row.mode);
        expect(lstatSync(target).mode&0o111).toBe(row.mode&0o111);
      }
    } finally { rmSync(directory,{recursive:true,force:true}); }
  }
});

test("frozen Cargo ingress prepares writable lock bytes only inside the owned overlay", () => {
  const directory=mkdtempSync(join(generated,"ol-"));
  const root=join(directory,"source"),overlay=join(directory,"overlay");
  try {
    mkdirSync(root);
    mkdirSync(overlay);
    const original=join(root,"Cargo.lock"), copy=join(overlay,"Cargo.lock");
    const lock=vectors[0]!.before;
    writeFileSync(original,lock);
    chmodSync(original,0o444);
    linkSync(original,copy);
    expect(()=>prepareFrozenWorkspaceLockV1(overlay,["update","--manifest-path",join(root,"Cargo.toml")])).toThrow("inside the owned overlay");
    prepareFrozenWorkspaceLockV1(overlay,["update","--manifest-path","Cargo.toml"]);
    expect(readFileSync(copy,"utf8")).toBe(lock);
    writeFileSync(copy,vectors[0]!.after);
    expect(readFileSync(original,"utf8")).toBe(lock);
    if(process.platform!=="win32")expect(lstatSync(original).mode&0o777).toBe(0o444);
  } finally { rmSync(directory,{recursive:true,force:true}); }
});
