from pathlib import Path
import sys
p=Path(sys.argv[1])/'🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone'
root=(p/'🦀️.rs').read_text()
assert 'pub const BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES: usize = semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES;' in root
s=(p/'📥️atomic-inbox.rs').read_text()
assert s.count('size>crate::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES')==1
assert 'size>BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES' not in s
print('Store atomic inbox uses the shared hot-message ceiling')
