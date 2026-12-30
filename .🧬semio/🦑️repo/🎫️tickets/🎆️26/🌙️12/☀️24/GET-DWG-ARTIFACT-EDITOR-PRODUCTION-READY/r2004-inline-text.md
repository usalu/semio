# 🔤 AC1018 inline text encoding

Added a standalone pre-2007 TV encoder with BS byte length and inline codepage bytes. Supported codepages are those accepted by the existing reader; unsupported pages, NUL, unrepresentable characters and lengths over 65535 bytes are rejected before the output changes. UTF-8 and ASCII use a direct path. The whole-file writer guard is unchanged and this primitive is not yet wired into object or class emission.

The neutral r2004-text.json includes Windows-1252, UTF-8 and empty cases with expected bits and bytes. A separate oracle uses WHATWG TextDecoder to verify codepage bytes and independent bit packing. TextDecoder was run successfully for all cases. The native regression compares exact wire bytes and reads aligned and unaligned strings with the existing DWG reader; it checks rejection and atomic output.

Focused repo test-rust request g49:84 is pending. No native test result or full AC1018 writer is claimed.
