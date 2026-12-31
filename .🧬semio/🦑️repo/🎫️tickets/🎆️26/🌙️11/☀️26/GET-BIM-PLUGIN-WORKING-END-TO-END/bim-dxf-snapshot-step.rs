            if self.visible.is_none() {
                self.visible = Some(VisibleUnderlays::default());
                budget -= 1;
                continue;
            }
            if !self.visible.as_ref().unwrap().complete {
                let visible = self.visible.as_mut().unwrap();
                if let Some(view) = viewport.drawn_view() {
                    if visible.scan < model.underlays.len() {
                        if let Some((id, order)) = underlays::visible_at(model, view, visible.scan) {
                            visible.queue.insert((order, id.to_owned()), ());
                        }
                        visible.scan += 1;
                    } else { visible.complete = true; }
                } else { visible.complete = true; }
                budget -= 1;
                continue;
            }
            let mut visible = self.visible.take().unwrap();
            let outcome = if let Some(id) = visible.current.as_ref() {
                let reference = underlays::placed_by_id(model, id).ok_or_else(|| format!("the underlay '{id}' changed during sheet export"));
                match reference {
                    Ok(reference) => self.advance_reference(model, viewport, &reference).map(|done| { if done { self.retiring = true; } }),
                    Err(error) => Err(error),
                }
            } else if let Some(((_order, id), ())) = visible.queue.pop_first() {
                visible.current = Some(id);
                Ok(())
            } else {
                self.viewport += 1;
                self.reference = 0;
                self.visible = None;
                budget -= 1;
                continue;
            };
            self.visible = Some(visible);
            outcome?;
