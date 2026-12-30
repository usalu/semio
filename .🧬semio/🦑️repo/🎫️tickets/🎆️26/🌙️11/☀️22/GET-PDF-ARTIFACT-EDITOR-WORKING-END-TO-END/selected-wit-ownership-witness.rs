use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct ObservedAllocator;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOC: ObservedAllocator = ObservedAllocator;

mod semio_framework {
    pub type Fault = &'static str;
    pub mod kernel {
        pub struct TurnResult { pub effects: Vec<Effect> }
        pub enum Effect {
            Other,
            DownloadSelectedMediaExport { port: String, parent_document_id: String, selector: SelectedMediaExportSelector },
        }
        pub enum SelectedMediaExportSelector {
            Attachment { id: String, canonical_revision: [u8;32] },
        }
    }
}
mod wit_effects {
    pub struct SelectedMediaRevision { pub first: u64, pub second: u64, pub third: u64, pub fourth: u64 }
    pub struct SelectedMediaAttachmentSelector { pub id: String, pub canonical_revision: SelectedMediaRevision }
    pub enum SelectedMediaExportSelector { Attachment(SelectedMediaAttachmentSelector) }
    pub struct DownloadSelectedMediaExportEffect { pub port: String, pub parent_document_id: String, pub selector: SelectedMediaExportSelector }
}
mod semio_plugin_abi {
    pub mod wasip2 { pub mod exports { pub mod semio { pub mod framework { pub mod reactor {
        pub struct TurnResult { pub effects: Vec<Effect> }
        pub enum Effect { Other(u8), DownloadSelectedMediaExport(crate::wit_effects::DownloadSelectedMediaExportEffect) }
    } } } } }
}
use semio_framework::kernel::{Effect, SelectedMediaExportSelector, TurnResult};
use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;

fn staging_fault(message: &'static str) -> semio_framework::Fault { message }

/*IMPLEMENTATION*/

enum TestRow {
    Other(u8),
    Selected(&'static str, &'static str, &'static str, [u8;32], [u64;4]),
}

fn exercise(rows: &[TestRow], valid: bool) {
    let source = TurnResult { effects: rows.iter().map(|row| match row {
        TestRow::Other(_) => Effect::Other,
        TestRow::Selected(port, parent, id, revision, _) => Effect::DownloadSelectedMediaExport {
            port: (*port).into(), parent_document_id: (*parent).into(),
            selector: SelectedMediaExportSelector::Attachment { id: (*id).into(), canonical_revision: *revision },
        },
    }).collect() };
    let pointers: Vec<_> = source.effects.iter().map(|effect| match effect {
        Effect::Other => None,
        Effect::DownloadSelectedMediaExport {port,parent_document_id,selector:SelectedMediaExportSelector::Attachment{id,..}} => Some([port.as_ptr(),parent_document_id.as_ptr(),id.as_ptr()]),
    }).collect();
    let prepared = source.effects.iter().zip(rows).map(|(effect,row)| match (effect,row) {
        (Effect::Other, TestRow::Other(marker)) => Ok(wit::Effect::Other(*marker)),
        (Effect::DownloadSelectedMediaExport {port,parent_document_id,selector:SelectedMediaExportSelector::Attachment{id,canonical_revision}}, TestRow::Selected(..)) => {
            admit_selected_wit_effect(port,parent_document_id,id)?;
            Ok(selected_wit_effect(String::new(), String::new(), String::new(), *canonical_revision))
        }
        _ => unreachable!(),
    }).collect::<Result<Vec<_>, semio_framework::Fault>>();
    assert_eq!(prepared.is_ok(), valid);
    let Ok(slots) = prepared else {
        for (effect, row) in source.effects.iter().zip(rows) {
            if let (Effect::DownloadSelectedMediaExport{port,parent_document_id,selector:SelectedMediaExportSelector::Attachment{id,..}},TestRow::Selected(expected_port, expected_parent, expected_id,..)) = (effect,row) {
                assert_eq!((port.as_str(),parent_document_id.as_str(),id.as_str()),(*expected_port,*expected_parent,*expected_id));
            }
        }
        return;
    };
    for slot in &slots {
        if let wit::Effect::DownloadSelectedMediaExport(effect) = slot {
            let wit_effects::SelectedMediaExportSelector::Attachment(info) = &effect.selector;
            assert_eq!([effect.port.capacity(),effect.parent_document_id.capacity(),info.id.capacity()],[0;3]);
        }
    }
    let slots_ptr = slots.as_ptr();
    let allocations = ALLOCS.load(Ordering::Relaxed);
    let output = publish_wit_turn(source, PreparedWitTurn(wit::TurnResult { effects: slots }));
    assert_eq!(ALLOCS.load(Ordering::Relaxed), allocations);
    assert_eq!(output.effects.as_ptr(),slots_ptr);
    assert_eq!(output.effects.len(), rows.len());
    for ((effect,row),before) in output.effects.iter().zip(rows).zip(pointers) {
        match (effect,row,before) {
            (wit::Effect::Other(actual), TestRow::Other(expected),None) => assert_eq!(actual,expected),
            (wit::Effect::DownloadSelectedMediaExport(effect), TestRow::Selected(port,parent,id,_,lanes), Some(addresses)) => {
                let wit_effects::SelectedMediaExportSelector::Attachment(info) = &effect.selector;
                let layout = &info.canonical_revision;
                assert_eq!([layout.first,layout.second,layout.third,layout.fourth],*lanes);
                assert_eq!((effect.port.as_str(),effect.parent_document_id.as_str(),info.id.as_str()),(*port,*parent,*id));
                assert_eq!([effect.port.as_ptr(),effect.parent_document_id.as_ptr(),info.id.as_ptr()],addresses);
            }
            _ => panic!("publication reordered or replaced an effect"),
        }
    }
}

fn main() {
    let cases: &[(&[TestRow],bool)] = &[/*FIXTURES*/];
    for (rows, valid) in cases { exercise(rows,*valid); }
    println!("{} selected WIT ownership cases passed",cases.len());
}
