        let layers = self.layers.get_or_insert_with(ReferenceLayers::default);
        if !layers.ready {
            if let Some(layer) = drawing_layers.get(layers.next) {
                if !layers.found && layers.hidden_at < reference.underlay.hidden_layers.len() {
                    layers.found = reference.underlay.hidden_layers[layers.hidden_at] == layer.name;
                    layers.hidden_at += 1;
                } else {
                    layers.styles.push(layer.style);
                    if layers.found { layers.hidden.push(layers.next as u32); }
                    layers.next += 1;
                    layers.hidden_at = 0;
                    layers.found = false;
                }
            } else { layers.ready = true; }
            return Ok(false);
        }
        let (of_layers, hidden) = (layers.styles.as_slice(), layers.hidden.as_slice());
