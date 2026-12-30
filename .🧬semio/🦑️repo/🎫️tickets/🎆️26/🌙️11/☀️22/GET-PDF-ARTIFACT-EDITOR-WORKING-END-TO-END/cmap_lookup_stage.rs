/// 🔎 Incremental ToUnicode lookup stage for insertion into the PDF CMap module.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnicodeFragment<'a> {
    Whole(&'a str),
    Shifted { source: &'a str, prefix_end: usize, suffix: char },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnicodeLookupStep<'a> {
    Pending,
    Complete(Option<UnicodeFragment<'a>>),
}

pub struct UnicodeLookup<'a> {
    mappings: &'a [PdfToUnicodeMapping],
    code: u32,
    index: usize,
    result: Option<Option<UnicodeFragment<'a>>>,
}

impl<'a> UnicodeLookup<'a> {
    pub fn new(map: &'a PdfToUnicode, code: u32) -> Self {
        Self { mappings: &map.mappings, code, index: 0, result: None }
    }

    pub fn step(&mut self, admitted: bool, cancelled: bool) -> UnicodeLookupStep<'a> {
        if let Some(result) = self.result { return UnicodeLookupStep::Complete(result); }
        if cancelled || !admitted { return UnicodeLookupStep::Pending; }
        let Some(mapping) = self.mappings.get(self.index) else {
            self.result = Some(None);
            return UnicodeLookupStep::Complete(None);
        };
        self.index += 1;
        let fragment = match mapping {
            PdfToUnicodeMapping::Char { code, text } if *code == self.code => Some(UnicodeFragment::Whole(text)),
            PdfToUnicodeMapping::Range { low, high, text } if (*low..=*high).contains(&self.code) => {
                if self.code == *low || text.is_empty() { Some(UnicodeFragment::Whole(text)) }
                else {
                    let (prefix_end, last) = text.char_indices().next_back().expect("nonempty text");
                    let suffix = (last as u32).checked_add(self.code - *low).and_then(char::from_u32).unwrap_or('\u{fffd}');
                    Some(UnicodeFragment::Shifted { source: text, prefix_end, suffix })
                }
            }
            _ => None,
        };
        if let Some(fragment) = fragment {
            self.result = Some(Some(fragment));
            UnicodeLookupStep::Complete(Some(fragment))
        } else { UnicodeLookupStep::Pending }
    }
}
