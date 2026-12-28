//! 🔖️ Bounded canonical byte-file roots retained by Puzzle 5D.

pub fn collect<'a>(urls: impl IntoIterator<Item = &'a str>, output: &mut [semio_os_kernel::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
    if !admit(1) { return None; }
    let mut written = 0;
    for (index, url) in urls.into_iter().enumerate() {
        if index >= 1024 || !admit(256) { return None; }
        let Some(line) = url.strip_prefix("semio-blob:") else { continue };
        if line.len() > 76 { return None; }
        let parsed = semio_os_kernel::StoredReference::parse(line);
        let Some([semio_os_kernel::StoredReference::Bytes(reference)]) = parsed.as_deref() else { return None };
        if semio_os_kernel::StoredReference::line(&[(*reference).into()])?.as_str() != line { return None; }
        *output.get_mut(written)? = *reference;
        written += 1;
    }
    output[..written].sort_unstable();
    if output[..written].windows(2).any(|pair| pair[0].root == pair[1].root && pair[0].byte_size != pair[1].byte_size) { return None; }
    Some(written)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
