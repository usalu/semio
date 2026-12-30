impl<'s> PageTexts<'s, '_> {
    fn visit<E>(&self, content: &dyn PdfProgram, objects: Vec<PageObject>, metrics: &mut FontMeasurements<'s>, depth: usize, visit: &mut impl FnMut(PageObject) -> Result<(), E>) -> Result<(), E> {
        let hidden = self.visible.map(|layers| layers.hidden_operators(content));
        let visibility = self.visible.zip(hidden.as_ref());
        for object in objects {
            if visibility.is_some_and(|(layers, hidden)| layers.hides(self.snapshot, self.page, &object, hidden)) {
                continue;
            }
            match object.kind {
                ObjectKind::Text => visit(object)?,
                ObjectKind::Form if depth < 24 => {
                    if let Some(form) = self.snapshot.form(&object.text) {
                        let inner = form_objects(self.snapshot, form, &object, object.ctm, metrics);
                        self.visit(&form.content, inner, metrics, depth + 1, visit)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn visit_page_texts<'a, E>(snapshot: &'a PdfSnapshot, index: usize, page: &'a PdfPage, metrics: &mut FontMeasurements<'a>, visible: Option<&Layers>, mut visit: impl FnMut(PageObject) -> Result<(), E>) -> Result<(), E> {
    let objects = page_objects(snapshot, index, page, metrics);
    PageTexts { snapshot, page, visible }.visit(&page.content, objects, metrics, 0, &mut visit)
}

fn page_texts<'a>(snapshot: &'a PdfSnapshot, index: usize, page: &'a PdfPage, metrics: &mut FontMeasurements<'a>, visible: Option<&Layers>) -> Vec<PageObject> {
    let mut found = Vec::new();
    visit_page_texts(snapshot, index, page, metrics, visible, |object| {
        found.push(object);
        Ok::<(), std::convert::Infallible>(())
    }).unwrap();
    found
}
