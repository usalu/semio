"""Step 1b, after 1a compiles: the program takes content in pieces (`begin-content`, `write-content`). No command reads
it yet."""
from common import *

before(WIT, '/// 🧊️ Hands the next `poll` the ONE cold', '''/// 📥️ Reserves content of `length` bytes under `transfer`; false past the program's grant.
  begin-content: func(transfer: string, length: u64) -> bool;
  /// ✍️ The next piece, in order; false for one out of order or too long.
  write-content: func(transfer: string, offset: u64, piece: list<u8>) -> bool;

  ''', 'write-content: func')
before(BRIDGE, "/// 📚️ Natural file pages are larger", '''/// 🎟️ Most bytes of one picked file on its way into the program: the image import's file bound.
const CONTENT_INTAKE_BYTES: usize = 64 * 1024 * 1024;

thread_local! {
    /// 📥️ The one file on its way in; a new one replaces it.
    static CONTENT_INTAKE: RefCell<Option<(String, ui_contract::window_resource::ByteIntake)>> = const { RefCell::new(None) };
}

/// 🎟️ `reactor::begin-content` body.
pub fn begin_content(transfer: String, length: u64) -> bool {
    let intake = usize::try_from(length).ok().and_then(|length| ui_contract::window_resource::ByteIntake::begin(length, CONTENT_INTAKE_BYTES));
    let admitted = intake.is_some();
    CONTENT_INTAKE.with(|slot| *slot.borrow_mut() = intake.map(|intake| (transfer, intake)));
    admitted
}

/// ✍️ `reactor::write-content` body.
pub fn write_content(transfer: String, offset: u64, piece: Vec<u8>) -> bool {
    CONTENT_INTAKE.with(|slot| match slot.borrow_mut().as_mut() {
        Some((held, intake)) if *held == transfer => usize::try_from(offset).is_ok_and(|offset| intake.write(offset, &piece)),
        _ => false,
    })
}

''', 'pub fn write_content')
before(MACRO, 'fn stage_cold_pair_page(page:', '''fn begin_content(transfer: String, length: u64) -> bool {
                $ensure();
                $crate::reactor::begin_content(transfer, length)
            }
            fn write_content(transfer: String, offset: u64, piece: Vec<u8>) -> bool {
                $ensure();
                $crate::reactor::write_content(transfer, offset, piece)
            }
            ''', 'fn write_content(')
replace(MOUNT, 'wit_bridge::{poll, read_content,', 'wit_bridge::{begin_content, poll, read_content, write_content,')
before(SCALE, 'async fn stage_cold_pair_page(', '''fn begin_content(_transfer: String, _length: u64) -> bool {
            false
        }

        fn write_content(_transfer: String, _offset: u64, _piece: Vec<u8>) -> bool {
            false
        }

        ''', 'fn write_content(')
print('step 1b applied')
