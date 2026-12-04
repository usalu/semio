"""🧪 Exercise the actual Store-bound array owner with the real workbook scanner."""
from pathlib import Path
import runpy
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = runpy.run_path(str(ticket / "audit-xlsx-retained-remove-real-array.py"))
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema/🧬️mutations/↩️retained-inverse/store-array-membership.rs"
rust = fixture["s"]
cut = " let mut slot=None;let mut denied=effect(NumericRemoveProof::receive_demand()"
assert rust.count(cut) == 1
rust = rust.replace(cut, " check_membership(&location, issued, address, expected==\"array\");\n" + cut)
glue = r'''
use array_proof::{StoreCellArrayMembership,StoreCellArrayStep};
fn check_membership(target:&StoreCellSource, snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxWorksheetAddress>, expected:bool){
    let birth=StoreCellArrayMembership::custody_demand();
    let mut slot=None;
    let mut other=snapshot; other.identity.0+=99; let mut e=effect(birth.copy_bytes,4);
    assert!(StoreCellArrayMembership::receive(target,other,address,&mut slot,&mut e).is_err());
    assert_eq!(e.performed_work(),0);
    StoreCellArrayMembership::receive(target,snapshot,address,&mut slot,&mut effect(birth.copy_bytes,3)).unwrap();
    assert!(slot.is_none());
    StoreCellArrayMembership::receive(target,snapshot,address,&mut slot,&mut effect(birth.copy_bytes,4)).unwrap();
    let mut membership=slot.take().unwrap();
    let mut budget=1;
    let mut done=None;
    let mut wrong=address;
    wrong.identity.0+=99;
    for _ in 0..50000{
        let (quote, work)=membership.next_demand(budget).unwrap();
        assert_eq!(membership.advance(target,snapshot,address,budget,&mut effect(quote.copy_bytes.saturating_sub(1),work)).work,0);
        assert!(membership.advance(target,snapshot,wrong,budget,&mut effect(quote.copy_bytes,work)).result.is_err());
        let turn=membership.advance(target,snapshot,address,budget,&mut effect(quote.copy_bytes,work));
        assert!(turn.work<=u128::from(work));
        match turn.result.unwrap(){
            StoreCellArrayStep::Progress(mark)=>assert!(mark.copied_bytes<=quote.copy_bytes),
            StoreCellArrayStep::NeedWork(mark,needed)=>{ assert!(mark.copied_bytes<=quote.copy_bytes); assert!(needed>budget);budget=needed;},
            StoreCellArrayStep::Member(mark,member)=>{assert!(mark.copied_bytes<=quote.copy_bytes);done=Some(member);break;}
        }
    }
    assert_eq!(done,Some(expected));
    assert_eq!(membership.authorizes_edit(target,snapshot,address),!expected);
    assert!(!membership.authorizes_edit(target,snapshot,wrong));
    membership.begin_close(&mut effect(birth.copy_bytes,1)).unwrap();
    for _ in 0..32{
        if membership.terminal_is_empty(){break;}
        let quote=membership.close_demand().unwrap();
        let denied=membership.close(&mut effect(quote.copy_bytes,0)).unwrap();
        assert!(matches!(denied,RetainedCloneStep::Progress(_)));
        membership.close(&mut effect(quote.copy_bytes,1)).unwrap();
    }
    assert!(membership.terminal_is_empty());
    let mut slot=Some(membership);
    StoreCellArrayMembership::retire(&mut slot,&mut effect(birth.copy_bytes,1)).unwrap();
    assert!(slot.is_none());
}
'''
rust += f'\n#[path="{source.resolve()}"] mod array_proof;\n' + glue
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text(rust)
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual Store array membership checks the authored coordinate with the real worksheet scanner")
