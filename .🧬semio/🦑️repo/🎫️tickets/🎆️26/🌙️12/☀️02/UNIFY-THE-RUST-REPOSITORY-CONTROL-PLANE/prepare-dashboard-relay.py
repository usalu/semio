"""Stage the existing PTY relay with a non-conflicting private socket name."""
from pathlib import Path
source = Path('/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/📡️relay/🦀️.rs')
target = Path('/Volumes/semio-input-proof/n/r/cancel-relay.rs')
original = source.read_text()
before = 'const SOCKET: &str = "p";'
after = 'const SOCKET: &str = "p9";'
assert original.count(before) == 1
target.write_text(original.replace(before, after))
