//! 🖼️ One stored image an operation names. The envelope line naming it is written by `🧱️byte-reference`.

/// 🖼️ One stored image an operation names: the extent and the root address of its tile tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageReference {
    pub root: [u8; 32],
    pub width: u32,
    pub height: u32,
}
