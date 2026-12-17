struct UiTree { layout_publication_epoch:u64,mounted_layout_active:usize,mounted_layout_generation:u64 }
impl UiTree { pub fn commit_inactive_layout(&mut self, generation: u64) -> bool {
        if generation == 0 { return false }
        let Some(next) = self.layout_publication_epoch.checked_add(1) else { return false };
        self.layout_publication_epoch = next;
        self.mounted_layout_active ^= 1;
        self.mounted_layout_generation = generation;
        true
    } }
#[test] fn overflow_refuses_before_mutation(){let mut t=UiTree{layout_publication_epoch:u64::MAX,mounted_layout_active:1,mounted_layout_generation:9};assert!(!t.commit_inactive_layout(10));assert_eq!((t.layout_publication_epoch,t.mounted_layout_active,t.mounted_layout_generation),(u64::MAX,1,9));}
#[test] fn zero_refuses_before_mutation(){let mut t=UiTree{layout_publication_epoch:3,mounted_layout_active:1,mounted_layout_generation:9};assert!(!t.commit_inactive_layout(0));assert_eq!((t.layout_publication_epoch,t.mounted_layout_active,t.mounted_layout_generation),(3,1,9));}
