import {readFileSync,existsSync} from 'node:fs';
import {resolve,relative,join} from 'node:path';
import assert from 'node:assert/strict';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/';
const snapshot=base+'🧬️schema/📸️snapshot/', pkg=snapshot+'📦️packages/🦀️rust/', next=snapshot+'🛬️receive/📦️packages/🦀️rust/';
const text=p=>readFileSync(p,'utf8'), once=(s,x)=>assert.equal(s.split(x).length-1,1,'anchor: '+x);
const manifest=text(pkg+'Cargo.toml'), root=text(pkg+'🦀️.rs'), paged=text(base+'🚪️io/💾️binary/📸️snapshot/🪪️paged.rs'), original=text(base+'🚪️io/💾️binary/📸️snapshot/🫴️original.rs'), codec=text(base+'🚪️io/💾️binary/📸️snapshot/🦀️.rs');
for(const x of ['pub struct PdfPagedRoleValidation {','impl SnapshotValidation<PdfSnapshot> for PdfPagedRoleValidation','self.coverage.advance(&value.objects,&role.identity,&role.dependencies,effect)','self.coverage.close_one(effect)'])once(paged,x);
for(const x of ['pub struct PdfRecordSource(RecordValue);','pub struct PdfRecordOrigin;','impl NativeValueSource for PdfRecordSource','impl NativeSourceOrigin<PdfRecordSource> for PdfRecordOrigin','impl DslOwnedReceivingField for PdfSnapshot','impl DslOwnedReceivingRecord for PdfSnapshot'])once(original,x);
once(root,'pub use semio_s_artifact_stdio_pdf_diff::standards::v1_7::subsets::base::schema::stream_roles;');once(codec,'StatefulSnapshotRecordReceiving::<Self,super::paged::PdfPagedRoleValidation>::admit_box');
const deps=['semio-s-artifact-stdio-pdf-model','semio-s-artifact-stdio-pdf-diff','semio-framework-dsl-record','semio-framework-value-native-owned','semio-framework-value','semio-os-kernel'];
const paths={};for(const name of deps){const lines=manifest.split('\n').filter(l=>l.startsWith(name+' ='));assert.ok(lines.length>=1,name);const m=lines[0].match(/path = "([^"]+)"/);if(m){const target=resolve(pkg,m[1]);assert.ok(existsSync(join(target,'Cargo.toml')),name);paths[name]=relative(resolve(next),target);}else{assert.match(lines[0],/workspace = true/);paths[name]='workspace';}}
assert.ok(!existsSync(next),'target already exists; inspect ownership');for(const f of ['Cargo.toml','🦀️.rs'])assert.ok(resolve(next,f).length<=256,'oversized support path');
const w='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml';once(text(w),'"🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust"');
const graph=JSON.parse(text('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/rel5.json'));assert.equal(graph.exit.status,0);const map=new Map(graph.graph.units.map(u=>[u.id,u]));
for(const name of deps){const units=graph.graph.units.filter(u=>u.compilerEnvironment?.CARGO_PKG_NAME===name);assert.ok(units.length,name);for(const unit of units){const pending=[unit.id], seen=new Set();while(pending.length){const id=pending.pop();if(seen.has(id))continue;seen.add(id);assert.ok(!id.startsWith('semio-s-artifact-stdio-pdf-snapshot-2-'),name+' historical cycle');for(const d of map.get(id)?.dependencies??[])pending.push(d.unit);}}}
console.log(JSON.stringify({version:1,mode:'check-only',supportManifest:next+'Cargo.toml',rootWorkspace:w,dependencyPaths:paths,historicalCapture:'rel5.json',caveat:'historical graph only; current transitive graph and proposed Rust types unverified'},null,2));
