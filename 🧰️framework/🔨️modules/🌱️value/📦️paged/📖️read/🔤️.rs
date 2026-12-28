//! 📝️ Neutral borrowed UTF-8 observation preserves the source storage.

/// 🪟️ A borrowed UTF-8 source exposes character-boundary-preserving chunks.
pub trait Utf8Text {
    fn text_bytes(&self) -> usize;
    fn text_chunk_count(&self) -> usize;
    fn text_chunk(&self, index: usize) -> Option<&str>;
}

impl<T: Utf8Text + ?Sized> Utf8Text for &T {
    fn text_bytes(&self) -> usize { (**self).text_bytes() }
    fn text_chunk_count(&self) -> usize { (**self).text_chunk_count() }
    fn text_chunk(&self, index: usize) -> Option<&str> { (**self).text_chunk(index) }
}

impl Utf8Text for str {
    fn text_bytes(&self) -> usize { self.len() }
    fn text_chunk_count(&self) -> usize { usize::from(!self.is_empty()) }
    fn text_chunk(&self, index: usize) -> Option<&str> { (index == 0 && !self.is_empty()).then_some(self) }
}

impl Utf8Text for String {
    fn text_bytes(&self) -> usize { self.len() }
    fn text_chunk_count(&self) -> usize { self.as_str().text_chunk_count() }
    fn text_chunk(&self, index: usize) -> Option<&str> { self.as_str().text_chunk(index) }
}

#[cfg(test)]
mod tests {
    use super::Utf8Text;

    fn check<T: Utf8Text + ?Sized>(source: &T, text: &str, bytes: usize, chunks: usize) {
        assert_eq!(source.text_bytes(), bytes);
        assert_eq!(source.text_chunk_count(), chunks);
        assert_eq!(source.text_chunk(0), (chunks != 0).then_some(text));
        assert_eq!(source.text_chunk(1), None);
    }

    #[test]
    fn borrowed_and_owned_text_preserve_utf8() {
        for (text, bytes, chunks) in [("", 0, 0), ("Grüße 🖍️", 15, 1)] {
            check(text, text, bytes, chunks);
            check(&text, text, bytes, chunks);
            check(&&text, text, bytes, chunks);
            check(&text.to_owned(), text, bytes, chunks);
        }
    }
}
