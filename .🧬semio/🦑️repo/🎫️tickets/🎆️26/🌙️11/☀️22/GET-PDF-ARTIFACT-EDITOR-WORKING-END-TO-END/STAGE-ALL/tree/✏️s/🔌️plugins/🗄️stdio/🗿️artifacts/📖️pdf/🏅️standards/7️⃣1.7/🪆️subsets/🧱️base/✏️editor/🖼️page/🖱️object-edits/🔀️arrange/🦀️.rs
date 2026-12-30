//! 🔀️ Stacking order, duplication and alignment of page objects inside one content stream. [ISO 32000-1 §8](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf)

use super::*;

const DUPLICATE_OFFSET: [f64; 2] = [12.0, -12.0];

/// 🧾️ The operator that closes the nesting level an opening operator starts.
fn closer(op: &PdfOp) -> Option<PdfOp> {
    match op {
        PdfOp::Save => Some(PdfOp::Restore),
        PdfOp::BeginMarkedContent { .. } | PdfOp::BeginMarkedContentWithProperties { .. } => Some(PdfOp::EndMarkedContent),
        PdfOp::BeginText => Some(PdfOp::EndText),
        _ => None,
    }
}

fn constructs_path(op: &PdfOp) -> bool {
    matches!(op, PdfOp::MoveTo { .. } | PdfOp::LineTo { .. } | PdfOp::Rectangle { .. } | PdfOp::ClosePath | PdfOp::CurveTo { .. } | PdfOp::CurveToInitial { .. } | PdfOp::CurveToFinal { .. })
}

/// 🗂️ The graphics state in force after `ops`, as the operators that rebuild it from the page's initial state; `Save` and marked-content openings stay so that levels can be closed and reopened.
fn state_program(ops: &[PdfOp]) -> Vec<PdfOp> {
    let mut program: Vec<PdfOp> = Vec::new();
    let mut path: Vec<PdfOp> = Vec::new();
    let mut clip = None;
    for op in ops {
        match op {
            PdfOp::Save | PdfOp::BeginMarkedContent { .. } | PdfOp::BeginMarkedContentWithProperties { .. } => program.push(op.clone()),
            PdfOp::Restore => {
                let level = program.as_slice().iter().rposition(|entry| *entry == PdfOp::Save).unwrap_or(0);
                program.truncate(level);
            }
            PdfOp::EndMarkedContent => {
                if let Some(at) = program.as_slice().iter().rposition(|entry| closer(entry) == Some(PdfOp::EndMarkedContent)) { program.remove(at); }
            }
            PdfOp::Clip | PdfOp::ClipEvenOdd => clip = Some(op.clone()),
            PdfOp::Stroke | PdfOp::CloseStroke | PdfOp::Fill | PdfOp::FillEvenOdd | PdfOp::FillStroke | PdfOp::FillStrokeEvenOdd | PdfOp::CloseFillStroke | PdfOp::CloseFillStrokeEvenOdd | PdfOp::EndPath => {
                if let Some(rule) = clip.take() {
                    program.append(&mut path);
                    program.extend([rule, PdfOp::EndPath]);
                }
                path.clear();
            }
            op if constructs_path(op) => path.push(op.clone()),
            PdfOp::MoveTextSetLeading { ty, .. } => program.push(PdfOp::SetLeading { leading: -ty }),
            PdfOp::NextLineShowTextSpaced { word_spacing, char_spacing, .. } => program.extend([PdfOp::SetWordSpacing { spacing: *word_spacing }, PdfOp::SetCharSpacing { spacing: *char_spacing }]),
            PdfOp::SetLineWidth { .. } | PdfOp::SetLineCap { .. } | PdfOp::SetLineJoin { .. } | PdfOp::SetMiterLimit { .. } | PdfOp::SetDash { .. } | PdfOp::SetRenderingIntent { .. } | PdfOp::SetFlatness { .. } | PdfOp::SetExtGState { .. } | PdfOp::Transform { .. }
            | PdfOp::SetStrokeColorSpace { .. } | PdfOp::SetFillColorSpace { .. } | PdfOp::SetStrokeColor { .. } | PdfOp::SetFillColor { .. } | PdfOp::SetStrokeColorN { .. } | PdfOp::SetFillColorN { .. } | PdfOp::SetStrokeGray { .. } | PdfOp::SetFillGray { .. }
            | PdfOp::SetStrokeRgb { .. } | PdfOp::SetFillRgb { .. } | PdfOp::SetStrokeCmyk { .. } | PdfOp::SetFillCmyk { .. } | PdfOp::SetCharSpacing { .. } | PdfOp::SetWordSpacing { .. } | PdfOp::SetHorizontalScale { .. } | PdfOp::SetLeading { .. }
            | PdfOp::SetFont { .. } | PdfOp::SetTextRenderingMode { .. } | PdfOp::SetTextRise { .. } => program.push(op.clone()),
            _ => {}
        }
    }
    program
}

/// 🎨️ The operators that paint `object` alone, without the state around it.
fn object_paint(content: &[PdfOp], object: &PageObject) -> Result<Vec<PdfOp>, Fault> {
    let op = content[object.end].clone();
    Ok(match object.kind {
        ObjectKind::Vector => {
            if op == PdfOp::EndPath { return Err(fault("a clipping path cannot be moved between layers or copied")); }
            content[object.start..object.end].iter().filter(|op| constructs_path(op)).cloned().chain([op]).collect()
        }
        ObjectKind::Text => {
            let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
            if placement.render_mode >= 4 { return Err(fault("text that clips cannot be moved between layers or copied")); }
            let mut paint = vec![PdfOp::BeginText, PdfOp::SetTextMatrix { matrix: placement.matrix }];
            match op {
                PdfOp::NextLineShowText { text } => paint.push(PdfOp::ShowText { text }),
                PdfOp::NextLineShowTextSpaced { text, .. } => paint.push(PdfOp::ShowText { text }),
                op => paint.push(op),
            }
            paint.push(PdfOp::EndText);
            paint
        }
        ObjectKind::Image | ObjectKind::Form | ObjectKind::Shading => vec![op],
        ObjectKind::Annotation => return Err(fault("annotations are stacked above the page content")),
    })
}

/// 🧳️ A self-contained program that repaints `object` exactly when run in the page's initial graphics state.
pub fn object_snippet(content: &[PdfOp], object: &PageObject) -> Result<Vec<PdfOp>, Fault> {
    Ok(isolated_snippet(content, object.end, object_paint(content, object)?))
}

/// 🫧️ `paint` wrapped in the graphics state in force before the operator at `at`.
fn isolated_snippet(content: &[PdfOp], at: usize, paint: Vec<PdfOp>) -> Vec<PdfOp> {
    let program = state_program(&content[..at]);
    let marked: Vec<PdfOp> = program.as_slice().iter().filter(|op| closer(op) == Some(PdfOp::EndMarkedContent)).cloned().collect();
    let mut snippet = marked.clone();
    snippet.push(PdfOp::Save);
    snippet.extend(program.into_iter().filter(|op| closer(op).is_none()));
    snippet.extend(paint);
    snippet.push(PdfOp::Restore);
    snippet.extend(marked.iter().map(|_| PdfOp::EndMarkedContent));
    snippet
}

/// 🧱️ One thing that is arranged as a whole: a single object, or the block whose every line is among `members`.
struct Unit<'a> {
    object: &'a PageObject,
    block: Option<BlockRuns>,
}

fn units<'a>(content: &[PdfOp], objects: &[PageObject], members: &[&'a PageObject]) -> Vec<Unit<'a>> {
    let ids: Vec<&str> = members.iter().map(|object| object.id.as_str()).collect();
    let mut units: Vec<Unit<'a>> = Vec::new();
    for &object in members {
        if units.iter().any(|unit| unit.block.as_ref().is_some_and(|block| block.runs.iter().any(|run| run.id == object.id))) { continue; }
        let block = BlockRuns::within(content, objects, object).filter(|block| block.runs.iter().all(|run| ids.contains(&run.id.as_str())));
        units.push(Unit { object, block });
    }
    units
}

/// 🧳️ The self-contained programs that repaint `members`, in order; a block whose every line is among them stays one block.
pub fn selection_snippets<'a>(content: &[PdfOp], objects: &[PageObject], members: &[&'a PageObject]) -> Result<Vec<(&'a PageObject, Vec<PdfOp>)>, Fault> {
    units(content, objects, members).into_iter().map(|unit| {
        let snippet = match &unit.block {
            Some(block) => isolated_snippet(content, block.first, block.paint()?),
            None => object_snippet(content, unit.object)?,
        };
        Ok((unit.object, snippet))
    }).collect()
}

/// 📥️ Inserts self-contained `snippet` at `at`, first leaving every open level there and afterwards restoring it; returns the inserted length.
fn insert_at_initial_state(content: &mut Vec<PdfOp>, at: usize, snippet: Vec<PdfOp>) -> usize {
    let program = state_program(&content[..at]);
    let mut inserted: Vec<PdfOp> = program.as_slice().iter().rev().filter_map(closer).collect();
    inserted.extend(snippet);
    inserted.extend(program);
    let length = inserted.len();
    content.splice(at..at, inserted);
    length
}

/// 🔎️ The first position at or after `at` that is outside any text object.
fn after_text(content: &[PdfOp], at: usize) -> usize {
    if before_text(content, at) == at { return at; }
    content[at..].iter().position(|op| *op == PdfOp::EndText).map_or(content.len(), |end| at + end + 1)
}

/// 🔎️ The start of the text object `at` lies inside, else `at`.
fn before_text(content: &[PdfOp], at: usize) -> usize {
    content[..at].iter().rposition(|op| matches!(op, PdfOp::BeginText | PdfOp::EndText)).filter(|&begin| content[begin] == PdfOp::BeginText).unwrap_or(at)
}

/// 📑️ The page's isolated content and its painted objects, addressed inside that content and listed back to front.
fn stacked_objects(snapshot: &PdfSnapshot, page_index: usize) -> Result<(Vec<PdfOp>, Vec<PageObject>), Fault> {
    let page = page_of(snapshot, page_index)?;
    let content = isolated_page_content(page)?;
    let shift = usize::from(content.len() > page.content.len());
    let mut objects = page_objects(snapshot, page_index, page, &mut FontMeasurements::new(snapshot));
    for object in &mut objects {
        if object.kind != ObjectKind::Annotation {
            object.start += shift;
            object.end += shift;
        }
    }
    objects.sort_by_key(|object| (object.kind == ObjectKind::Annotation, object.end));
    Ok((content, objects))
}

/// 📐️ The horizontal and vertical displacement of each selected rectangle `[x, y, width, height]` for one alignment or distribution.
fn displacements(operation: &str, boxes: &[[f64; 4]]) -> Result<Vec<[f64; 2]>, Fault> {
    let least = if operation.starts_with("distribute") { 3 } else { 2 };
    if boxes.len() < least { return Err(fault(format!("'{operation}' needs at least {least} selected objects"))); }
    let low = |axis: usize| boxes.iter().map(|rect| rect[axis]).fold(f64::INFINITY, f64::min);
    let high = |axis: usize| boxes.iter().map(|rect| rect[axis] + rect[axis + 2]).fold(f64::NEG_INFINITY, f64::max);
    let each = |axis: usize, target: &dyn Fn(&[f64; 4]) -> f64| boxes.iter().map(|rect| { let mut delta = [0.0; 2]; delta[axis] = target(rect) - rect[axis]; delta }).collect();
    Ok(match operation {
        "align-left" => each(0, &|_| low(0)),
        "align-center" => each(0, &|rect| (low(0) + high(0) - rect[2]) / 2.0),
        "align-right" => each(0, &|rect| high(0) - rect[2]),
        "align-top" => each(1, &|rect| high(1) - rect[3]),
        "align-middle" => each(1, &|rect| (low(1) + high(1) - rect[3]) / 2.0),
        "align-bottom" => each(1, &|_| low(1)),
        "distribute-horizontal" | "distribute-vertical" => {
            let axis = usize::from(operation == "distribute-vertical");
            let mut order: Vec<usize> = (0..boxes.len()).collect();
            order.sort_by(|&a, &b| (boxes[a][axis] + boxes[a][axis + 2] / 2.0).total_cmp(&(boxes[b][axis] + boxes[b][axis + 2] / 2.0)));
            let (first, last, inner) = (order[0], order[order.len() - 1], &order[1..order.len() - 1]);
            let start = boxes[first][axis] + boxes[first][axis + 2];
            let gap = (boxes[last][axis] - start - inner.iter().map(|&index| boxes[index][axis + 2]).sum::<f64>()) / (inner.len() + 1) as f64;
            let mut deltas = vec![[0.0; 2]; boxes.len()];
            let mut position = start + gap;
            for &index in inner {
                deltas[index][axis] = position - boxes[index][axis];
                position += boxes[index][axis + 2] + gap;
            }
            deltas
        }
        other => return Err(fault(format!("unknown arrangement '{other}'"))),
    })
}

/// 🔄️ The rectangle `[x, y, width, height]` as it appears on a page shown turned clockwise by `rotate` degrees.
fn upright(rotate: i32, [x, y, w, h]: [f64; 4]) -> [f64; 4] {
    match rotate.rem_euclid(360) {
        90 => [y, -(x + w), h, w],
        180 => [-(x + w), -(y + h), w, h],
        270 => [-(y + h), x, h, w],
        _ => [x, y, w, h],
    }
}

/// ↩️ The page-space movement that shows as `[dx, dy]` on a page turned clockwise by `rotate` degrees.
fn native(rotate: i32, [dx, dy]: [f64; 2]) -> [f64; 2] {
    match rotate.rem_euclid(360) {
        90 => [-dy, dx],
        180 => [-dx, -dy],
        270 => [dy, -dx],
        _ => [dx, dy],
    }
}

/// 🔀️ Restacks, duplicates, aligns or distributes the comma-separated objects of one page as one change.
pub fn arrange_objects(snapshot: &PdfSnapshot, page_index: usize, ids: &str, operation: &str) -> Result<Vec<PdfMutation>, Fault> {
    let (mut content, objects) = stacked_objects(snapshot, page_index)?;
    let ids: Vec<&str> = ids.split(',').filter(|id| !id.is_empty()).collect();
    let selected: Vec<&PageObject> = objects.iter().filter(|object| ids.contains(&object.id.as_str())).collect();
    if selected.is_empty() || selected.len() != ids.len() { return Err(fault("select objects of one page to arrange them")); }
    for object in &selected {
        if !object_displayed(snapshot, &object.id) {
            return Err(refuse(PdfFault::ContentPreserved, format!("PDF object {} is preserved but not displayed", object.id)).with_param("page", (page_index + 1).to_string()));
        }
    }
    let rotate = snapshot.pages[page_index].rotate;
    if operation.starts_with("align") || operation.starts_with("distribute") {
        let units = units(&content, &objects, &selected);
        let boxes: Vec<[f64; 4]> = units.iter().map(|unit| upright(rotate, unit.block.as_ref().map_or_else(|| union_box(std::iter::once(unit.object)), BlockRuns::bounds))).collect();
        let deltas = displacements(operation, &boxes)?;
        let mut changes = Vec::new();
        let mut painted = false;
        for (Unit { object, block }, delta) in units.into_iter().zip(deltas).rev() {
            let [dx, dy] = native(rotate, delta);
            if dx.abs() < 1e-6 && dy.abs() < 1e-6 { continue; }
            match object.kind {
                ObjectKind::Annotation => {
                    let (at, mut annotation) = annotation_at(snapshot, page_index, &object.id)?;
                    let [left, bottom, right, top] = annotation.rect;
                    place_annotation(&mut annotation, [left.min(right) + dx, bottom.min(top) + dy, left.max(right) + dx, bottom.max(top) + dy]);
                    changes.push(PdfMutation::SetAnnotation(SetAnnotation { index: page_index, at, annotation }));
                }
                ObjectKind::Shading => return Err(fault("a shading fills its clip region and cannot be aligned")),
                _ => {
                    match block {
                        Some(mut block) => {
                            block.content = content.clone();
                            block.translate(&mut content, dx, dy)?;
                        }
                        None => translate_object(&mut content, object, dx, dy)?,
                    }
                    painted = true;
                }
            }
        }
        if painted { changes.push(PdfMutation::SetPageContent(SetPageContent::over(snapshot, page_index, pdf_content(content)))); }
        return Ok(changes);
    }
    let mut snippet: Vec<PdfOp> = selection_snippets(&content, &objects, &selected)?.into_iter().flat_map(|(_, snippet)| snippet).collect();
    let others: Vec<&PageObject> = objects.iter().filter(|object| object.kind != ObjectKind::Annotation && !ids.contains(&object.id.as_str())).collect();
    let (lowest, highest) = (selected[0].end, selected[selected.len() - 1].end);
    let at = match operation {
        "front" => content.len(),
        "back" => 0,
        "forward" => match others.iter().find(|object| object.end > highest) { Some(next) => after_text(&content, next.end + 1), None => return Ok(Vec::new()) },
        "backward" => match others.iter().rev().find(|object| object.end < lowest) { Some(previous) => before_text(&content, previous.start), None => return Ok(Vec::new()) },
        "duplicate" => {
            let [x, y] = native(rotate, DUPLICATE_OFFSET);
            for index in (0..snippet.len()).rev() {
                if snippet[index] == PdfOp::Save && (index == 0 || closer(&snippet[index - 1]) != Some(PdfOp::EndText)) {
                    snippet.insert(index + 1, PdfOp::Transform { matrix: [1.0, 0.0, 0.0, 1.0, x, y] });
                }
            }
            after_text(&content, highest + 1)
        }
        other => return Err(fault(format!("unknown arrangement '{other}'"))),
    };
    let length = insert_at_initial_state(&mut content, at, snippet);
    if operation != "duplicate" {
        for object in selected.iter().rev() {
            let mut object = (*object).clone();
            if object.end >= at {
                object.start += length;
                object.end += length;
            }
            if object.kind == ObjectKind::Text { delete_text(&mut content, &object)?; } else { delete_paint(&mut content, &object); }
        }
    }
    Ok(vec![PdfMutation::SetPageContent(SetPageContent::over(snapshot, page_index, pdf_content(content)))])
}
