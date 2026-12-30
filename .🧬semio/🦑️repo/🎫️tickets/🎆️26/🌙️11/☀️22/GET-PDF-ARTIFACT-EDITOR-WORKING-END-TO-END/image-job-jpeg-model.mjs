import fs from "node:fs";
import assert from "node:assert/strict";
const s=fs.readFileSync("🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs","utf8");
const a=s.indexOf("pub fn advance(&mut self,source:&str"),b=s.indexOf("pub fn cancel(&mut self)",a);
assert(a>=0&&b>a);const advance=s.slice(a,b);
for(const x of ["source.as_ptr()as usize!=self.source_identity||source.len()!=self.source_length","grant.maximum_items","self.step(source,child,effect)","remaining_work_units()","next_copy_byte_demand()","next_capacity_byte_demand()"])assert(advance.includes(x),x);
class Model{
constructor(id,length){Object.assign(this,{id,length,steps:0,cancelled:false,transferred:false})}
advance(id,length,items,copy,capacity){if(this.cancelled)throw Error("cancelled");if(this.transferred)throw Error("transferred");if(id!==this.id||length!==this.length)throw Error("identity");if(items&&copy>=4&&capacity>=8&&this.steps<3)this.steps++;return this.steps}
take(copy){if(this.cancelled)throw Error("cancelled");if(this.transferred||this.steps!==3)throw Error("incomplete");if(copy<8)return null;this.transferred=true;return "image"}
}
const job=new Model(1,31);assert.throws(()=>job.advance(2,31,1,4,8),/identity/);assert.equal(job.advance(1,31,1,4,7),0);for(let n=1;n<=3;n++)assert.equal(job.advance(1,31,1,4,8),n);assert.equal(job.take(0),null);assert.equal(job.take(8),"image");assert.throws(()=>job.take(8),/incomplete/);
const cancel=new Model(1,31);cancel.advance(1,31,1,4,8);cancel.cancelled=true;assert.throws(()=>cancel.advance(1,31,1,4,8),/cancelled/);
console.log("source anchors and detached model passed; production JPEG phases not executed");
