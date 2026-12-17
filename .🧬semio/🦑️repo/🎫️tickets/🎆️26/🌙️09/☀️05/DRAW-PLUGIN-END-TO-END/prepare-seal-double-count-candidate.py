from pathlib import Path

target = Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime/⏭️cursor/🪞️surface-shadow-and-record-read/🦀️.rs")
original_bytes = target.read_bytes()
newline = "\r\n" if b"\r\n" in original_bytes else "\n"
original = original_bytes.decode().replace("\r\n", "\n")
old = """                let allocated = self.assembly.allocated_bytes()?;
                let bytes = usage.bytes.checked_add(fixed).and_then(|bytes| bytes.checked_add(allocated)).unwrap_or(usize::MAX);
"""
new = """                let allocated = self.assembly.allocated_bytes()?;
                let bytes = usage.bytes.max(allocated).checked_add(fixed).unwrap_or(usize::MAX);
"""
assert original.count(old) == 1 and target.read_bytes() == original_bytes
target.write_bytes(original.replace(old, new).replace("\n", newline).encode())
print(target)
