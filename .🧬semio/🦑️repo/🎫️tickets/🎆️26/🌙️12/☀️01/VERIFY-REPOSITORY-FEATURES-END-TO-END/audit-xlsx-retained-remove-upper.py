"""🧪 Exercise actual upper InsertCell constructor with the paid removal inverse draft."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-inverse.py'))
s=prior['main']
upper=next(Path('✏️s').rglob('🧬️mutations/🧽️remove-cell/🦀️.rs')).read_text()
a=upper.index('impl semio_s_artifact_stdio_xlsx_base_retained_store::NumericRemovalMutation');b=upper.index('impl protocol::MutationKind',a)
upper=upper[a:b].replace('semio_s_artifact_stdio_xlsx_base_retained_store::','crate::')
s=s.replace('impl NumericRemoveMutationSource for (){}','#[derive(Debug)] pub struct RemoveCell; impl NumericRemoveMutationSource for RemoveCell{}')
s=s.replace('((),XlsxCellAddress{','(RemoveCell,XlsxCellAddress{')
s=s.replace("NumericRemovalSources<'_,'_,'_,'_,()>","NumericRemovalSources<'_,'_,'_,'_,RemoveCell>")
s=s.replace('#[derive(Debug)]struct InsertCell{address:XlsxCellVacancyAddress,value:XlsxCellValue,node:Option<()>}', 'mod insert_cell{use super::*;#[derive(Debug)]pub struct InsertCell{pub address:XlsxCellVacancyAddress,pub value:XlsxCellValue,pub node:Option<()>}} #[derive(Debug)]enum XlsxMutation{InsertCell(insert_cell::InsertCell),RemoveCell(RemoveCell),Other}')
s=s.replace('use draft::NumericRemovalInverseDraft as Draft;','use upper::NumericRemovalInverseDraft as Draft;')
s=s.replace('Draft::<InsertCell>::receive_demand()', 'Draft::receive_demand()')
s=s.replace('owner.advance(revision,sources,&mut output,&mut issued(&mut paid,q,w-1,7),|address,value|InsertCell{address,value,node:None})','upper::advance_numeric_removal_inverse(owner,revision,sources,&mut output,&mut issued(&mut paid,q,w-1,7))')
s=s.replace('owner.advance(revision,sources,&mut output,&mut issued(&mut paid,q,w,7),|address,value|InsertCell{address,value,node:None})','upper::advance_numeric_removal_inverse(owner,revision,sources,&mut output,&mut issued(&mut paid,q,w,7))')
s=s.replace('let [item]=entries.as_slice() else{panic!()};let a=&item.address;', 'let [XlsxMutation::InsertCell(item)]=entries.as_slice() else{panic!()};let a=&item.address;')
bridge=r"""
pub trait NumericRemovalMutation{type Remove;fn numeric_removal(&self)->Option<&Self::Remove>;fn numeric_removal_inverse(address:XlsxCellVacancyAddress,value:XlsxCellValue)->Self;}
mod cell_address{pub use crate::XlsxCellVacancyAddress;}
"""
helper=r"""
pub type NumericRemovalInverseDraft=crate::draft::NumericRemovalInverseDraft<XlsxMutation>;
pub fn advance_numeric_removal_inverse(draft:&mut NumericRemovalInverseDraft,revision:&NumericRemovalRevision,sources:NumericRemovalSources<'_,'_,'_,'_,RemoveCell>,output:&mut Option<Vec<XlsxMutation>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{draft.advance(revision,sources,output,effect,<XlsxMutation as NumericRemovalMutation>::numeric_removal_inverse)}
"""
s=s.replace('use probe::NumericRemovalInverseInputs;','use probe::NumericRemovalInverseInputs; pub use probe::{NumericRemovalRevision,NumericRemovalSources}; pub use draft::NumericRemovalInverseDraft; '+bridge+' mod upper {use super::*; '+upper+helper+'}')
s=s.replace('fn main(){','fn main(){assert!(<XlsxMutation as NumericRemovalMutation>::numeric_removal(&XlsxMutation::RemoveCell(RemoveCell)).is_some());assert!(<XlsxMutation as NumericRemovalMutation>::numeric_removal(&XlsxMutation::Other).is_none());',1)
s=s.replace('use probe::{NumericRemovalRevision,NumericRemovalSources,NumericRemovalRevisionStep};','use probe::NumericRemovalRevisionStep;')
with tempfile.TemporaryDirectory(prefix='numeric-removal-upper-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
print('Actual upper InsertCell constructor passed typed inverse interruption law')
