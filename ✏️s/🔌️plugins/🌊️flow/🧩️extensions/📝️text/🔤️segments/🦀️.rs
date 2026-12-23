//! 🔤️ User-visible characters: a text with the boundaries of its extended grapheme clusters, and the search that respects them.
//! @see https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries

use crate::work::Tick;
use semio_ui_tui_core::text::clusters;

/// 🧩️ A text with the byte offset of every user-visible character.
pub struct Segmented {
    pub text: String,
    starts: Vec<usize>,
}

impl Segmented {
    /// 🔪️ Finds the boundaries in slices.
    pub async fn new(text: String, tick: &Tick) -> Self {
        let mut starts = Vec::new();
        let (mut at, mut counted) = (0, 0);
        for cluster in clusters(&text) {
            starts.push(at);
            at += cluster.len();
            if at - counted >= 64 {
                tick.advance(at - counted).await;
                counted = at;
            }
        }
        tick.advance(at - counted).await;
        starts.push(at);
        Self { text, starts }
    }

    /// 🔡️ The same characters in a case-insensitive form, index for index.
    pub async fn folded(&self, tick: &Tick) -> Self {
        let mut text = String::with_capacity(self.text.len());
        let mut starts = Vec::with_capacity(self.starts.len());
        for index in 0..self.len() {
            starts.push(text.len());
            text.extend(self.get(index).chars().flat_map(char::to_uppercase).flat_map(char::to_lowercase));
            tick.advance(self.get(index).len()).await;
        }
        starts.push(text.len());
        Self { text, starts }
    }

    /// 📏️ Number of user-visible characters.
    pub fn len(&self) -> usize {
        self.starts.len() - 1
    }

    /// 👁️ The character at `index`.
    pub fn get(&self, index: usize) -> &str {
        &self.text[self.starts[index]..self.starts[index + 1]]
    }

    /// 📍️ Byte offset of the character at `index`; the length of the text for `len`.
    pub fn offset(&self, index: usize) -> usize {
        self.starts[index]
    }

    /// ✂️ The characters from `from` up to `to`.
    pub fn slice(&self, from: usize, to: usize) -> &str {
        &self.text[self.starts[from]..self.starts[to.max(from)]]
    }

    /// 🔢️ Index of the character that contains the byte offset.
    pub fn index_of(&self, byte: usize) -> usize {
        self.starts.binary_search(&byte).unwrap_or_else(|next| next - 1)
    }

    /// 🚧️ Whether a match may begin or end at the byte offset; a carriage return and a line feed may be taken apart.
    pub fn is_boundary(&self, byte: usize) -> bool {
        self.starts.binary_search(&byte).is_ok() || (byte > 0 && self.text.as_bytes()[byte - 1] == b'\r' && self.text.as_bytes()[byte] == b'\n')
    }

    /// 🔎️ Byte range of the first occurrence of a non-empty needle at or after `from` that covers whole characters.
    pub async fn find(&self, needle: &str, mut from: usize, tick: &Tick) -> Option<(usize, usize)> {
        while let Some(found) = self.text.get(from..)?.find(needle) {
            let (start, end) = (from + found, from + found + needle.len());
            if self.is_boundary(start) && self.is_boundary(end) {
                return Some((start, end));
            }
            tick.advance(found + needle.len()).await;
            from = start + self.text[start..].chars().next()?.len_utf8();
        }
        None
    }

    /// 🔁️ Byte ranges of all non-overlapping occurrences of a non-empty needle.
    pub async fn occurrences(&self, needle: &str, tick: &Tick) -> Vec<(usize, usize)> {
        let mut found = Vec::new();
        let mut from = 0;
        while let Some((start, end)) = self.find(needle, from, tick).await {
            found.push((start, end));
            tick.advance(end - from).await;
            from = end;
        }
        found
    }
}
