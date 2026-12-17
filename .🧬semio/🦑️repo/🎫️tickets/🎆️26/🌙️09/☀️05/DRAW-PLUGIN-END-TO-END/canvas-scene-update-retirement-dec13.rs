use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_ui_retained_tree::tree::NodeKey;

fn pointer_texts(owner: &ScenePointerTarget) -> impl Iterator<Item = &String> {
    let key = match &owner.key {
        NodeKey::Explicit(key) => Some(key),
        NodeKey::Positional(..) => None,
    };
    [&owner.host_id, &owner.window_id, &owner.surface_id].into_iter().chain(key)
}

fn pointer_texts_mut(owner: &mut ScenePointerTarget) -> impl Iterator<Item = &mut String> {
    let key = match &mut owner.key {
        NodeKey::Explicit(key) => Some(key),
        NodeKey::Positional(..) => None,
    };
    [&mut owner.host_id, &mut owner.window_id, &mut owner.surface_id].into_iter().chain(key)
}

impl CanvasSceneUpdate {
    fn owned_texts(&self) -> impl Iterator<Item = &String> {
        let mount = self.new_mount.iter().flat_map(|mount| {
            std::iter::once(&mount.key).chain(mount.mount.iter().chain(&mount.camera).flat_map(pointer_texts))
        });
        self.retired_controller.iter().chain(&self.controller).chain(pointer_texts(&self.owner)).chain(mount)
    }

    fn owned_texts_mut(&mut self) -> impl Iterator<Item = &mut String> {
        let mount = self.new_mount.iter_mut().flat_map(|mount| {
            std::iter::once(&mut mount.key).chain(mount.mount.iter_mut().chain(&mut mount.camera).flat_map(pointer_texts_mut))
        });
        self.retired_controller.iter_mut().chain(&mut self.controller).chain(pointer_texts_mut(&mut self.owner)).chain(mount)
    }

    /// 📏 Quotes the next original text allocation, including empty strings that retained capacity.
    pub fn next_close_demand(&self) -> Option<RetainedCloneGrant> {
        let text = self.owned_texts().find(|text| text.capacity() != 0)?;
        Some(RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: std::mem::size_of::<String>(),
            maximum_release_bytes: text.capacity(),
            maximum_depth: 1,
            ..Default::default()
        })
    }

    /// ♻️ Returns a receipt for one exact text deallocation.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        let demand = self.next_close_demand()?;
        if grant.maximum_items < demand.maximum_items
            || grant.maximum_copy_bytes < demand.maximum_copy_bytes
            || grant.maximum_release_bytes < demand.maximum_release_bytes
            || grant.maximum_depth < demand.maximum_depth
        {
            return None;
        }
        let text = self.owned_texts_mut().find(|text| text.capacity() != 0)?;
        if text.capacity() != demand.maximum_release_bytes {
            return None;
        }
        drop(std::mem::take(text));
        Some(RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: demand.maximum_copy_bytes,
            released_bytes: demand.maximum_release_bytes,
            ..Default::default()
        })
    }
}
