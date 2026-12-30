fn cursor_boundary(op: &PdfOp) -> Option<bool> {
    match op {
        PdfOp::EndText | PdfOp::BeginText | PdfOp::SetTextMatrix { .. } | PdfOp::NextLine | PdfOp::MoveText { .. } | PdfOp::NextLineShowText { .. } | PdfOp::NextLineShowTextSpaced { .. } => Some(false),
        PdfOp::ShowText { .. } | PdfOp::ShowTextArray { .. } => Some(true),
        _ => None,
    }
}

fn restore_for(object: &PageObject, required: bool) -> Result<Vec<PdfOp>, Fault> {
    let mut restore = Vec::new();
    if required {
        let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
        let inverse = invert(placement.line).ok_or_else(|| fault("cannot restore a singular text line matrix"))?;
        let (advance, _) = apply(inverse, placement.next_origin.0, placement.next_origin.1);
        restore.push(PdfOp::SetTextMatrix { matrix: placement.line });
        append_advance(&mut restore, advance, object.font_size, placement.horizontal_scale)?;
    }
    Ok(restore)
}

pub fn text_cursor_after(content: &[PdfOp], object: &PageObject) -> Result<Vec<PdfOp>, Fault> {
    let required = content[object.end + 1..].iter().find_map(cursor_boundary).unwrap_or(false);
    restore_for(object, required)
}

pub fn cursor_restore_flags<'a>(content: impl DoubleEndedIterator<Item = &'a PdfOp> + ExactSizeIterator) -> Vec<bool> {
    let mut next = false;
    let mut flags = vec![false; content.len()];
    for (index, op) in content.enumerate().rev() {
        flags[index] = next;
        if let Some(value) = cursor_boundary(op) { next = value; }
    }
    flags
}

fn restyled_sequence(object: &PageObject, paint: PdfOp, name: String, size: f64) -> Vec<PdfOp> {
    let mut replacement = Vec::new();
    let paint = show_with_explicit_line(paint, &mut replacement);
    replacement.extend([PdfOp::SetFont { name, size }, paint]);
    if !object.font.is_empty() { replacement.push(PdfOp::SetFont { name: object.font.clone(), size: object.font_size }); }
    replacement
}

pub fn restyle_text(content: &mut Vec<PdfOp>, object: &PageObject, paint: PdfOp, name: String, size: f64) -> Result<(), Fault> {
    let mut replacement = restyled_sequence(object, paint, name, size);
    replacement.extend(text_cursor_after(content, object)?);
    content.splice(object.end..=object.end, replacement);
    Ok(())
}

pub fn planned_text(op: &PdfOp, object: &PageObject, text: &str, name: String, required: bool) -> Result<Vec<PdfOp>, Fault> {
    let paint = showing(op, text)?;
    if name != object.font {
        let mut replacement = restyled_sequence(object, paint, name, object.font_size);
        replacement.extend(restore_for(object, required)?);
        return Ok(replacement);
    }
    let restore = restore_for(object, required)?;
    let mut replacement = vec![paint];
    replacement.extend(restore);
    Ok(replacement)
}

pub fn replace_shown_text(content: &mut Vec<PdfOp>, object: &PageObject, text: &str, name: String) -> Result<(), Fault> {
    let required = content[object.end + 1..].iter().find_map(cursor_boundary).unwrap_or(false);
    let replacement = planned_text(&content[object.end], object, text, name, required)?;
    content.splice(object.end..=object.end, replacement);
    Ok(())
}

pub fn linear_emit<'a>(content: impl ExactSizeIterator<Item = &'a PdfOp>, mut plans: Vec<(usize, Vec<PdfOp>)>) -> Result<Vec<PdfOp>, Fault> {
    let mut previous = content.len();
    for (index, _) in &plans {
        if *index >= previous { return Err(fault("text replacement indices must be unique and descending")); }
        previous = *index;
    }
    let mut result = Vec::new();
    for (index, op) in content.enumerate() {
        if plans.last().is_some_and(|(at, _)| *at == index) {
            result.extend(plans.pop().expect("checked text replacement plan").1);
        } else {
            result.push(op.clone());
        }
    }
    Ok(result)
}
