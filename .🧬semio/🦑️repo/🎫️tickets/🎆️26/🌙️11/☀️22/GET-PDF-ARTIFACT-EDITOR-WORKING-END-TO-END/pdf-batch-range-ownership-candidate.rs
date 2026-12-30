fn page_selection_ranges(selection: &str, count: usize) -> impl Iterator<Item = Result<(usize, usize), Fault>> + '_ {
    selection.split(',').map(str::trim).filter(|part| !part.is_empty()).map(move |part| {
        let (first, last) = part.split_once('-').map_or((part, part), |(first, last)| (first.trim(), last.trim()));
        let (first, last) = (first.parse::<usize>(), last.parse::<usize>());
        let (Ok(first), Ok(last)) = (first, last) else { return Err(fault(format!("'{part}' is not a page range"))) };
        if first == 0 || last < first || last > count {
            return Err(fault(format!("page range '{part}' is outside the {count} pages")));
        }
        Ok((first - 1, last - 1))
    })
}

/// 🔢 Reads 1-based page numbers and ranges such as `1-3,5` into ascending-or-given 0-based indices.
pub fn parse_page_selection(selection: &str, count: usize) -> Result<Vec<usize>, Fault> {
    let mut picks = Vec::new();
    for range in page_selection_ranges(selection, count) {
        let (first, last) = range?;
        picks.extend(first..=last);
    }
    if picks.is_empty() {
        return Err(fault("a page selection needs at least one page"));
    }
    Ok(picks)
}

/// 🧮 Admits sorted, unique positions for batch edits before expanding any overlapping ranges.
pub fn parse_batch_page_selection(selection: &str, count: usize) -> Result<Vec<usize>, Fault> {
    let mut ranges: Vec<_> = page_selection_ranges(selection, count).collect::<Result<_, _>>()?;
    if ranges.is_empty() {
        return Err(fault("a page selection needs at least one page"));
    }
    ranges.sort_unstable();
    let mut picks = Vec::new();
    let mut next = 0;
    for (first, last) in ranges {
        picks.extend(first.max(next)..=last);
        next = next.max(last + 1);
    }
    Ok(picks)
}
