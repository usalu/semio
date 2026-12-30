    fn kids(&mut self, value: &'a PdfObject, owner: Option<&ElementKey>, page: Option<usize>, figure: Option<usize>) -> bool {
        struct Path { parent: Option<usize>, position: usize }
        struct Frame<'a> { items: &'a [PdfObject], next: usize, object: Option<ObjRef>, path: Option<usize>, page: Option<usize>, figure: Option<usize> }
        fn items<'a>(graph: &Graph<'a>, value: &'a PdfObject) -> &'a [PdfObject] {
            match graph.resolve(value) { Some(PdfObject::Array(items)) => items, _ => std::slice::from_ref(value) }
        }
        let mut paths = Vec::<Path>::new();
        let mut parent = None;
        if let Some(owner) = owner {
            for &position in &owner.path { paths.push(Path { parent, position }); parent = Some(paths.len() - 1); }
        }
        let mut stack = vec![Frame { items: items(&self.graph, value), next: 0, object: owner.map(|key| key.object), path: parent, page, figure }];
        let mut emitted_path_units = 0usize;
        while let Some(frame) = stack.last_mut() {
            if frame.next == frame.items.len() { stack.pop(); continue; }
            if self.visited == MAXIMUM_NODES { return true; }
            let position = frame.next;
            frame.next += 1;
            self.visited += 1;
            let item = &frame.items[position];
            let (object, path) = match item {
                PdfObject::Ref(reference) => {
                    if !self.seen.insert((u64::from(reference.num), u64::from(reference.gen))) { continue; }
                    (Some(*reference), None)
                }
                _ => {
                    if frame.object.is_some() {
                        paths.push(Path { parent: frame.path, position });
                        (frame.object, Some(paths.len() - 1))
                    } else { (None, None) }
                }
            };
            let Some(resolved) = self.graph.resolve(item) else { continue };
            if let PdfObject::Int(marked) = resolved {
                if let Some(figure) = frame.figure {
                    self.figures[figure].page = self.figures[figure].page.or(frame.page);
                    self.figures[figure].marked.push(*marked);
                }
                continue;
            }
            let Some(entries) = dictionary(resolved) else { continue };
            let own_page = self.page_of(entries, frame.page);
            let inside = match (name(entry(entries, "Type")), name(entry(entries, "S"))) {
                (Some("MCR"), _) => {
                    if let (Some(figure), Some(PdfObject::Int(marked))) = (frame.figure, entry(entries, "MCID")) {
                        self.figures[figure].page = self.figures[figure].page.or(own_page);
                        self.figures[figure].marked.push(*marked);
                    }
                    continue;
                }
                (Some("OBJR"), _) | (_, None) => continue,
                (_, Some(raw)) => {
                    let role = self.roles.get(raw).copied().unwrap_or(raw);
                    let mut inside = frame.figure;
                    if FIGURES.contains(&role) {
                        if let Some(object) = object {
                            let mut reversed = Vec::new();
                            let mut cursor = path;
                            while let Some(index) = cursor {
                                if emitted_path_units + reversed.len() == MAXIMUM_NODES { return true; }
                                reversed.push(paths[index].position);
                                cursor = paths[index].parent;
                            }
                            emitted_path_units += reversed.len();
                            reversed.reverse();
                            self.figures.push(Figure { key: ElementKey { object, path: reversed }, role: role.to_string(), alternative: text(entry(entries, "Alt")), page: own_page, marked: Vec::new() });
                            inside = Some(self.figures.len() - 1);
                        }
                    }
                    inside
                }
            };
            if let Some(kids) = entry(entries, "K") {
                stack.push(Frame { items: items(&self.graph, kids), next: 0, object, path, page: own_page, figure: inside });
            }
        }
        false
    }
