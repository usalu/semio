/// 📦️ Charges the same intrinsic octet cost before converting native payloads to owned values.
fn source_octet_cost(length: usize) -> usize {
    length.saturating_mul(2).saturating_add(2)
}

/// 🪶️ Cheap lower bound on the existing source estimate for the largest native payload lanes.
fn binary_source_exceeds(snapshot: &PdfSnapshot, limit: usize) -> bool {
    let images = snapshot.images.iter().filter_map(|image| match &image.body {
        PdfImageBody::Samples { packed } => Some(packed.len()),
        PdfImageBody::Artifact { .. } => None,
    });
    let attachments = snapshot.embedded_files.iter().map(|file| file.data.len());
    let objects = snapshot.objects.iter().filter_map(|object| match &object.value {
        PdfObject::Stream { data, .. } => Some(data.len()),
        PdfObject::Str(bytes) => Some(bytes.len()),
        _ => None,
    });
    images.chain(attachments).chain(objects).try_fold(limit, |remaining, length| {
        remaining.checked_sub(source_octet_cost(length))
    }).is_none()
}
