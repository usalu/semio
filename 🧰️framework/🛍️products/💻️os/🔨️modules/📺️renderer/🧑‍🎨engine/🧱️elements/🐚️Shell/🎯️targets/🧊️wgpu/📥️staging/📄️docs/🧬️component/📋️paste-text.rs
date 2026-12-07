fn without_one_trailing_line_break(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix(['\r', '\n']))
        .unwrap_or(text)
}

fn clipboard_text_bytes(text: &str) -> impl Iterator<Item = u8> + '_ {
    let mut bytes = without_one_trailing_line_break(text).bytes().peekable();
    std::iter::from_fn(move || {
        let byte = bytes.next()?;
        if byte == b'\r' {
            bytes.next_if_eq(&b'\n');
            Some(b'\n')
        } else {
            Some(byte)
        }
    })
}

/// 📋 Compares the exact text lane across platform line-ending conventions without a second copy.
pub(super) fn same_clipboard_text(left: &str, right: &str) -> bool {
    left == right || clipboard_text_bytes(left).eq(clipboard_text_bytes(right))
}
