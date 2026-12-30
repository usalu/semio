"""🔬 Recreate the pinned Rust filesystem transaction for an isolated regression."""

import hashlib
from pathlib import Path

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
SOURCE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️engine-sets/🦀️.rs")
PIN = "a327cc7cc15f4e031cb7f3d672ba0b49b09d7a888570767b18dc29d104d13cbb"


def main():
    """📎 Bind extracted filesystem functions to the exact reviewed production source."""
    raw = SOURCE.read_bytes()
    if hashlib.sha256(raw).hexdigest() != PIN:
        raise ValueError("reviewed engine-set source has changed")
    source = raw.decode()
    types = source[source.index("pub struct File {"):source.index("fn log(")]
    kernel = source[source.index('#[cfg(target_os = "macos")]'):source.index("#[cfg(test)]")]
    header = (TICKET / "set-exchange-probe.rs.txt").read_text()
    with (OUTPUT / "sx.rs").open("x") as stream:
        stream.write(header + types + kernel)
    print(hashlib.sha256((OUTPUT / "sx.rs").read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
