from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-shared-index-writer"
out.mkdir(parents=True, exist_ok=True)
writer = (stage / "store-array-vacant-route/writer.rs").read_text()
writer = writer.replace('    witness::{VacantCellWitness, VacantTarget}};', '    witness::{VacantCellWitness, VacantTarget}, authority::StoreSharedStringCatalogProof, authorized};')
writer = writer.replace('with_prefix(VacantNumericCell::receive_quote(), size_of::<Option<Self>>() + size_of::<Option<VacantCellWitness>>())', 'with_prefix(authorized::quote()?, size_of::<Option<Self>>() + size_of::<Option<VacantCellWitness>>())')
writer = writer.replace("witness: &mut Option<VacantCellWitness>, parent: Node<'_>, value: Value<'_>,\n        output:", "witness: &mut Option<VacantCellWitness>, parent: Node<'_>, value: Value<'_>,\n        draft: Draft<'_>, root: Node<'_>, sheet: Node<'_>, catalog: Option<&StoreSharedStringCatalogProof>,\n        output:")
writer = writer.replace('let result = VacantNumericCell::receive(source, parent, value, &mut author, effect);', '''let result = match value.get() {
            XlsxCellValue::SharedString(_) => authorized::receive(source, catalog.ok_or_else(invalid)?, draft, root, sheet, parent, value, &mut author, effect),
            _ => VacantNumericCell::receive(source, parent, value, &mut author, effect),
        };''')
assert 'XlsxCellValue::SharedString(_) => authorized::receive' in writer
assert writer.count('VacantNumericCell::receive(source, parent, value, &mut author, effect)') == 1
(out / "writer.rs").write_text(writer)
base = (stage / "store-shared-index-authority/fixture.rs").read_text()
base = base.replace('pub type OriginalWorkActionIdentity=u64;', 'pub type OriginalWorkActionIdentity=u64;pub use crate::RetainedCloneClose;')
base = base.replace('pub fn route(&self,draft:Ref', 'pub fn route(&self,draft:Ref')
base = base.replace('effect:&RetainedAllocationEffect<\'_>)->Result<(),ValueError>{if effect.issuer!=7||effect.action==self.action||draft.reference_identity()!=self.draft||root.reference_identity()!=self.root||sheet.reference_identity()!=self.sheet{return Err(ValueError::invariant("vacancy route"))}Ok(())}', 'effect:&RetainedAllocationEffect<\'_>)->Result<VacantTarget,ValueError>{if effect.issuer!=7||effect.action==self.action||draft.reference_identity()!=self.draft||root.reference_identity()!=self.root||sheet.reference_identity()!=self.sheet{return Err(ValueError::invariant("vacancy route"))}Ok(VacantTarget)}')
base = base.replace(' impl VacantCellWitness{pub fn route', ' #[derive(Clone,Copy)]pub(super) struct VacantTarget;\n impl VacantCellWitness{pub fn check_inputs(&self,parent:Ref<\'_,XmlNode>,value:Ref<\'_,XlsxCellValue>,effect:&RetainedAllocationEffect<\'_>)->Result<(),ValueError>{use crate::author::VacantNumericWitness;self.confirm(parent,value,effect).map(|_|())}pub fn route')
base += (out / "support.rs").read_text()
base += '\nmod numeric_author {pub(super) use crate::author::VacantNumericCell;}\n'
base += '\n#[path="' + str(out / "writer.rs") + '"]mod writer;\n'
base += (out / "law.rs").read_text()
assert 'Result<VacantTarget,ValueError>' in base and 'pub fn check_inputs' in base
(out / "fixture.rs").write_text(base)
