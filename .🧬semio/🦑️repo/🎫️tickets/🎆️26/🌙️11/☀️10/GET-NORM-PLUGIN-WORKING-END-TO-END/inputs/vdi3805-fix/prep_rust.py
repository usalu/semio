import re,sys,os
R="stage/tree/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/"
A=R+"🏅️standards/🔖️1/🪆️subsets/✳️any/"
def rd(p): return open(p,encoding="utf-8").read()
def wr(p,s): open(p,"w",encoding="utf-8").write(s)
def sub(p,old,new,count=1):
    s=rd(p); assert s.count(old)>=1,(p,old[:60]); 
    if count==1: assert s.count(old)==1,(p,old[:60],s.count(old))
    wr(p,s.replace(old,new))
def gone(p,pat,flags=0,n=None):
    s=rd(p); s2,k=re.subn(pat,"",s,flags=flags); assert k>0 and (n is None or k==n),(p,pat,k); wr(p,s2)

snap=A+"🧬️schema/📸️snapshot/🦀️.rs"
sub(snap,"    #[state(artifact)]\n    pub index: CatalogIndex,\n","")
sub(snap,"impl Default for Vdi3805Snapshot {","impl Vdi3805Snapshot {\n    /// 🔍️ The searchable catalogue index, derived from `catalog.products` on every call and never stored or persisted.\n    pub fn index(&self) -> CatalogIndex {\n        CatalogIndex::from_catalog(&self.catalog)\n    }\n}\n\nimpl Default for Vdi3805Snapshot {")

cm=A+"🧬️schema/📸️snapshot/📚️catalog-model/🦀️.rs"
s=rd(cm)
old1="""/// 🔍️ Product index entry.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct CatalogIndexEntry {"""
new1="""/// 🔍️ Product index entry: a derived view of one catalogue product, never stored.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogIndexEntry {"""
assert old1 in s; s=s.replace(old1,new1)
old2="""/// 📚️ Searchable catalogue index.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct CatalogIndex {
    #[dsl(table)]
    pub entries"""
new2="""/// 📚️ Searchable catalogue index, derived from the catalogue products by [`CatalogIndex::from_catalog`] and never stored or persisted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogIndex {
    pub entries"""
assert old2 in s; s=s.replace(old2,new2); wr(cm,s)

fx=A+"🧬️schema/📸️snapshot/🧪️reference-fixture/🦀️.rs"
s=rd(fx)
s,k=re.subn(r"\n    let index = CatalogIndex::from_catalog\(&catalog\);","",s); assert k==2,k
s,k=re.subn(r"\n        index,\n","\n",s); assert k==2,k
s,k=re.subn(r"\n    (doc\.)?index = CatalogIndex::from_catalog\(&doc\.catalog\);","",s); assert k>=5,k
s=s.replace("BoundingBox, CatalogIndex, CatalogueProduct","BoundingBox, CatalogueProduct"); assert "CatalogIndex" not in s
wr(fx,s)

art=A+"🧬️schema/🦀️.rs"
sub(art,"    #[state(artifact)]\n    pub index: CatalogIndex,\n","")
sub(art,"            index: self.index.clone(),\n","")
sub(art,"            index: snapshot.index,\n","")
s=rd(art); s=s.replace("use semio_s_artifact_norm_vdi3805_model::{CatalogIndex, ","use semio_s_artifact_norm_vdi3805_model::{"); wr(art,s)

diff=A+"🧬️schema/🔺️diff/🦀️.rs"
sub(diff,"        if self.products.is_some() {\n            next.index = semio_s_artifact_norm_vdi3805_model::CatalogIndex::from_catalog(&next.catalog);\n        }\n","")
dt=A+"🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs"
sub(dt,"async fn the_derived_index_follows_the_product_rows()","async fn the_derived_index_follows_the_product_rows_without_being_stored()")
sub(dt,"    assert_eq!(after.index, semio_s_artifact_norm_vdi3805_model::CatalogIndex::from_catalog(&after.catalog));","    assert!(after.index().entries.iter().any(|entry| entry.product_id == \"VLV-50-002\"));\n    assert!(!base.index().entries.iter().any(|entry| entry.product_id == \"VLV-50-002\"));")

mt=A+"🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"
s=rd(mt); s,k=re.subn(r"(after_\w+)\.index\.entries",r"\1.index().entries",s); assert k==4,k; wr(mt,s)

mu=A+"🧬️schema/🧬️mutations/🦀️.rs"
sub(mu,"//! `catalog.index` is derived state that mirrors `catalog.products` (`CatalogIndex::from_catalog`): no product leaf names an index entry,\n//! `Vdi3805Diff::apply` re-derives it whenever the products change.","//! The catalogue index is derived state that is never stored (`Vdi3805Snapshot::index`): no product leaf names an index entry.")
sub(A+"🧬️schema/🧬️mutations/🗑️remove-product/🔺️diff/🦀️.rs","sparse diff construction; the derived `catalog.index` follows in `Vdi3805Diff::apply`.","sparse diff construction.")
for p in ["🏷️rename-product","🎛️change-product-configuration"]:
    f=A+f"🧬️schema/🧬️mutations/{p}/🔺️diff/🦀️.rs"
    s=rd(f); s=re.sub(r"\n//! `catalog\.index` follows in `Vdi3805Diff::apply`\.","",s); wr(f,s)
    print(rd(f).split("\n")[:4])
ap=A+"🧬️schema/📸️snapshot/🧪️reference-fixture/🦀️.rs"

cr=A+"🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs"
s=rd(cr); s,k=re.subn(r"\n    doc\.index = CatalogIndex::from_catalog\(&doc\.catalog\);","",s); assert k==1
s=s.replace("AccessoryLink, CatalogIndex, CompositionLink","AccessoryLink, CompositionLink"); assert "CatalogIndex" not in s; wr(cr,s)

root=R+"🦀️.rs"; sub(root,"use semio_s_artifact_norm_vdi3805_model::CatalogIndex;\n","")
s=rd(root); print([l for l in s.split("\n") if "CatalogIndex" in l])
ut=R+"🧪️tests/🔬️unit/🦀️.rs"; s=rd(ut); s=s.replace("doc.index.","doc.index()."); wr(ut,s)

tm=A+"🚪️io/📝️text/🧬️mutations/🦀️.rs"; sub(tm,"{CatalogIndexEntry, CatalogueProduct,","{CatalogueProduct,")
for f in ["💾️binary","📝️text"]:
    p=A+f"🚪️io/{f}/📸️snapshot/🦀️.rs"; s=rd(p); s=s.replace("{CatalogIndex, CharacteristicCurve,","{CharacteristicCurve,").replace("{GenericAttributes, CatalogIndex, CharacteristicCurve,","{GenericAttributes, CharacteristicCurve,"); assert "CatalogIndex" not in s; wr(p,s)

cat=A+"🧬️schema/💡️inferences/📚️document-checks/🗃️catalog/🦀️.rs"
sub(cat,"use product_and_index_checks::{check_unique_product_ids, check_dangling_index_entries, check_products, check_index_entries};","use product_and_index_checks::{check_unique_product_ids, check_products};")
s=rd(cat); s,k=re.subn(r"\n    check_dangling_index_entries\(document, &mut out, &product_ids\);",'',s); assert k==1
s,k=re.subn(r"\n    check_index_entries\(document, &mut out\);",'',s); assert k==1; wr(cat,s)
pi=A+"🧬️schema/💡️inferences/📚️document-checks/🗃️catalog/🗃️product-index/🦀️.rs"
s=rd(pi)
a=s.index("/// 🔗 Checks that every index entry points at a declared product.")
b=s.index("/// 📦 Checks the identity, the records and the geometry of every product.")
s=s[:a]+s[b:]
c=s.index("/// 📇 Checks the sheet, the nominal size and the tags of every index entry")
s=s[:c].rstrip()+"\n"
wr(pi,s)
