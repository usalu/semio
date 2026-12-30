"""Step 1a: the program answers `read-content`. Nothing holds content yet, so every answer is none; compiles alone."""
from common import *

before(WIT, '/// 🧊️ Hands the next `poll` the ONE cold', '''/// 🫧️ One piece, at most 1 MiB, of content a view names by the blob store's root; none once the program let it go.
  /// SYNC so `wit-bindgen` frees the returned list after the call.
  read-content: func(root: string, offset: u64, limit: u32) -> option<list<u8>>;

  ''', 'read-content: func')
before(BRIDGE, "/// 📚️ Natural file pages are larger", '''thread_local! {
    /// 🫧️ What the views of this program name right now.
    static VIEW_CONTENT: RefCell<ui_contract::window_resource::ByteContent> = RefCell::new(Default::default());
}

/// 📤️ `reactor::read-content` body.
pub fn read_content(root: String, offset: u64, limit: u32) -> Option<Vec<u8>> {
    let offset = usize::try_from(offset).ok()?;
    VIEW_CONTENT.with(|content| content.borrow().read(&root, offset, limit as usize).map(<[u8]>::to_vec))
}

''', 'pub fn read_content')
before(MACRO, 'fn stage_cold_pair_page(page:', '''fn read_content(root: String, offset: u64, limit: u32) -> Option<Vec<u8>> {
                $ensure();
                $crate::reactor::read_content(root, offset, limit)
            }
            ''', 'fn read_content(')
replace(MOUNT, 'wit_bridge::{poll, stage_cold_pair_page, stage_command_page};', 'wit_bridge::{poll, read_content, stage_cold_pair_page, stage_command_page};')
before(SCALE, 'async fn stage_cold_pair_page(', '''fn read_content(_root: String, _offset: u64, _limit: u32) -> Option<Vec<u8>> {
            None
        }

        ''', 'fn read_content(')
print('step 1a applied')
