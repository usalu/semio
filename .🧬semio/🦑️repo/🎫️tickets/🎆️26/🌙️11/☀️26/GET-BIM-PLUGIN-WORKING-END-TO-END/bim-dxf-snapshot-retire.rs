        if let Some(mut entry) = self.blocks.last_entry() {
            if let Some(path) = entry.get_mut().last_mut() {
                if path.4.pop().is_none() { entry.get_mut().pop(); }
            } else { entry.remove(); }
            return false;
        }
        if let Some(layers) = self.layers.as_mut() {
            if layers.styles.pop().is_some() || layers.hidden.pop().is_some() { return false; }
            self.layers = None;
            return false;
        }
        true