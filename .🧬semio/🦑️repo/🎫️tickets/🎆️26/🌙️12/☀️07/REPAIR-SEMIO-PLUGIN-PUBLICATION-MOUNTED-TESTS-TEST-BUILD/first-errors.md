# 🩹 First Errors of `semio-plugin-publication-mounted-tests` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:54:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:16)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:16:91
   |
16 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: capacit...
   |                                                                                     ^^^^^^^^^^^ not found in the crate root
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
   |
 2 + use crate::effect_harness::funded_copy;
   |
help: if you import `funded_copy`, refer to it directly
   |
16 -             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: 64 };
16 +             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: 64 };
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:39)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:39:87
   |
39 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maxi...
   |                                                                                     ^^^^^^^^^^^ not found in the crate root
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
   |
 2 + use crate::effect_harness::funded_copy;
   |
help: if you import `funded_copy`, refer to it directly
   |
39 -         let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 };
39 +         let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 };
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:76)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:76:91
   |
76 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maxi...
   |                                                                                     ^^^^^^^^^^^ not found in the crate root
   |
help: consider importing this function
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
   |
 2 + use crate::effect_harness::funded_copy;
   |
help: if you import `funded_copy`, refer to it directly
   |
76 -             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 };
76 +             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: bytes, maximum_depth: 64 };
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:139)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:139:91
    |
139 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, max...
    |                                                                                     ^^^^^^^^^^^ not found in the crate root
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
    |
  2 + use crate::effect_harness::funded_copy;
    |
help: if you import `funded_copy`, refer to it directly
    |
139 -             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
139 +             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:169)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:169:91
    |
169 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, max...
    |                                                                                     ^^^^^^^^^^^ not found in the crate root
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
    |
  2 + use crate::effect_harness::funded_copy;
    |
help: if you import `funded_copy`, refer to it directly
    |
169 -             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: demand, maximum_depth: 64 };
169 +             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: demand, maximum_depth: 64 };
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:221)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:221:91
    |
221 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, max...
    |                                                                                     ^^^^^^^^^^^ not found in the crate root
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
    |
  2 + use crate::effect_harness::funded_copy;
    |
help: if you import `funded_copy`, refer to it directly
    |
221 -             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
221 +             let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:244)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:244:145
    |
244 | ...aximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: demand, maximum_d...
    |                                                ^^^^^^^^^^^ not found in the crate root
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
    |
  2 + use crate::effect_harness::funded_copy;
    |
help: if you import `funded_copy`, refer to it directly
    |
244 -             let demand = owner.next_close_byte_demand().unwrap(); let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: demand, maximum_depth: 64 };
244 +             let demand = owner.next_close_byte_demand().unwrap(); let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: 0, maximum_release_bytes: demand, maximum_depth: 64 };
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:267)

```text
error[E0425]: cannot find function `funded_copy` in the crate root
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/../../../🧾️receipt/🧪️tests/🦀️.rs:267:95
    |
267 | ...   let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: capaci...
    |                                                                                     ^^^^^^^^^^^ not found in the crate root
    |
help: consider importing this function
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧪️tests/🥣️companion/🧾️receipt/🦀️.rs:2:1
    |
  2 + use crate::effect_harness::funded_copy;
    |
help: if you import `funded_copy`, refer to it directly
    |
267 -                 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: crate::funded_copy(64), maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: 64 };
267 +                 let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: funded_copy(64), maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: 64 };
    |
```
