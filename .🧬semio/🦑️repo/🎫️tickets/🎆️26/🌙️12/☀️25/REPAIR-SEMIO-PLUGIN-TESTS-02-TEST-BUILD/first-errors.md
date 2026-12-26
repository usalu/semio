# 🩹 First Errors of `semio-plugin-tests-02` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-m17 at 2026-12-25T16:36:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍐️tests-02/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🪆️child/../../../../🧪️tests/🔬️app-child-member-registry/🦀️.rs:212)

```text
error: cannot construct `semio_plugin_decl_views::child_view::ChildContentRoot` with struct literal syntax due to private fields
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍐️tests-02/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🪆️child/../../../../🧪️tests/🔬️app-child-member-registry/🦀️.rs:212:203
    |
212 | ...ew(), ChildContentView { root: Some(std::sync::Arc::new(ChildContentRoot { pages: std::array::from_fn(|_| None), len: 0 })) }));
    |                                                            ^^^^^^^^^^^^^^^^
    |
    = note: ...and other private field `identity` that was not provided
help: consider using the `Default` trait
    |
212 -             let ((mut registry, original), birth) = observe_heap_allocations_on_this_thread(|| (ArtifactFixedRegistry::<ChildContentRetirement>::new(), ChildContentView { root: Some(std::sync::Arc::new(ChildContentRoot { pages: std::array::from_fn(|_| None), len: 0 })) }));
212 +             let ((mut registry, original), birth) = observe_heap_allocations_on_this_thread(|| (ArtifactFixedRegistry::<ChildContentRetirement>::new(), ChildContentView { root: Some(std::sync::Arc::new(<ChildContentRoot as std::default::Default>::default())) }));
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍐️tests-02/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🪆️child/../../../../🧪️tests/🔬️app-child-member-registry/🦀️.rs:304)

```text
error: cannot construct `semio_plugin_decl_views::child_view::ChildContentRoot` with struct literal syntax due to private fields
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍐️tests-02/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🪆️child/../../../../🧪️tests/🔬️app-child-member-registry/🦀️.rs:304:118
    |
304 | ...thread(||ChildContentView{root:Some(std::sync::Arc::new(ChildContentRoot{pages:std::array::from_fn(|_|None),len:0}))});let held=...
    |                                                            ^^^^^^^^^^^^^^^^
    |
    = note: ...and other private field `identity` that was not provided
help: consider using the `Default` trait
    |
304 -         let (original,heap)=observe_heap_allocations_on_this_thread(||ChildContentView{root:Some(std::sync::Arc::new(ChildContentRoot{pages:std::array::from_fn(|_|None),len:0}))});let held=heap.requested_bytes;assert_eq!(heap.released_bytes,0);let pointer=std::sync::Arc::as_ptr(original.root.as_ref().unwrap());let base=semio_framework_time_travel::TimeTravelBase{content_revision:[7;32]};
304 +         let (original,heap)=observe_heap_allocations_on_this_thread(||ChildContentView{root:Some(std::sync::Arc::new(<ChildContentRoot as std::default::Default>::default()))});let held=heap.requested_bytes;assert_eq!(heap.released_bytes,0);let pointer=std::sync::Arc::as_ptr(original.root.as_ref().unwrap());let base=semio_framework_time_travel::TimeTravelBase{content_revision:[7;32]};
    |
```
