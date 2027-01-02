import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),parent=join(generated,"bim-ifc-column-reader-guard-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const receipt=await readFile(join(parent,"review.json"));const baseReviewSha256="59ed9ce01a54e7e982a076a67d96b89719b98ba13cae56797bf2920a7f257e33";assert.equal(sha(receipt),baseReviewSha256);
const row=JSON.parse(receipt.toString()).changes.find((r:any)=>r.path.endsWith("📖️reader/🦀️.rs"));assert.ok(row);assert.equal(row.after,"91bc351c49db7877c7e3c7a12e2c69855ec220efa52aaa306ff67ba6a7e6a0b1");
const bytes=await readFile(join(parent,row.after));assert.equal(sha(bytes),row.after);let source=bytes.toString();
const old=`    /// 🌍️ The world placement of an \`IfcLocalPlacement\` chain.
    pub fn world(&self, value: &Part21Value) -> Rigid {
        match self.follow_args(value, "IFCLOCALPLACEMENT") {
            Some(args) => {
                let (Some(parent), Some(placement)) = (args.first(), args.get(1)) else { return Rigid::IDENTITY };
                let relative = self.axis_placement(placement);
                if parent.is_unset() {
                    relative
                } else {
                    relative.transformed_by(&self.world(parent))
                }
            }
            None => Rigid::IDENTITY,
        }
    }`;
const replacement=`    /// 🌍️ The world placement of an \`IfcLocalPlacement\` chain; cycles return identity within the document's instance bound.
    pub fn world(&self, value: &Part21Value) -> Rigid {
        let mut current = value;
        let mut result = Rigid::IDENTITY;
        let mut remaining = self.document.instances.len();
        let mut checkpoint = value.as_ref_id();
        let mut power = 1usize;
        let mut span = 0usize;
        loop {
            let Some(args) = self.follow_args(current, "IFCLOCALPLACEMENT") else { return result };
            if remaining == 0 { return Rigid::IDENTITY; }
            remaining -= 1;
            let (Some(parent), Some(placement)) = (args.first(), args.get(1)) else { return result };
            result = result.transformed_by(&self.axis_placement(placement));
            if parent.is_unset() { return result; }
            let Some(next) = parent.as_ref_id() else { return result };
            span += 1;
            if checkpoint == Some(next) { return Rigid::IDENTITY; }
            if span == power {
                checkpoint = Some(next);
                power = power.saturating_mul(2);
                span = 0;
            }
            current = parent;
        }
    }`;
assert.equal(source.split(old).length,2,"unique placement traversal anchor");source=source.replace(old,replacement);
const out=join(generated,"bim-ifc-world-placement-stage");await mkdir(out,{recursive:true});const after=sha(source);await writeFile(join(out,after),source);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256,changes:[{path:row.path,before:row.after,after,source:"object",stage:"guest"}]},null,2)+"\n";
await writeFile(join(out,"review.json"),review);console.log(JSON.stringify({reviewSha256:sha(review),after}));
