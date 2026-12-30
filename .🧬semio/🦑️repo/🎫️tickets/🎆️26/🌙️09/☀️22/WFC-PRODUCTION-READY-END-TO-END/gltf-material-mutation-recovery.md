# glTF mutation source recovery

The full native source sweep reached a split glTF mutation crate whose first declared material rename module was missing. The existing direct declarations then exposed twenty more missing source files. The g1-m10 declaring package entry matched the live entry byte for byte (`fa14e16ebd871f847128573fc7c286da29aea8174d49ae34e04b29e62e111a07`). I recovered the twenty-one exact authored paths from that peer after validating each returned digest. Five other peers with the matching declaring package entry lacked the initial target.

The repository’s normalized source evaluator resolved 50 source records across WASI p2 and Darwin in its test configuration and reported zero failures (`20261227T061335100Z-98693-b9x0uq`). The held `a44e48bacc17…` hub lock graph did not have a dependency path from `semio-hub-wfc-component` to this mutation crate. The repaired owners still matter for the upcoming all-component model pass. No compilation or glTF mutation replay was run for these recovered files.

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🏷️rename/🦀️.rs` `461b1265baf59f5f5506abcee7479eb2b797187e6c3eecc83c4df9d5b11398cf`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🎨️change-base-color/🦀️.rs` `422a0ae647b0e4d7889d5bef6aadfb68579fc6c12a3a0d78aa629fce618fc1be`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🪩️change-metallic-roughness/🦀️.rs` `0d7e5a0fb33a8e2f37a794345c4d76e104e49f0514f8cf800fae2cf718da8a5a`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/💡️change-emissive/🦀️.rs` `8b32b676c7b46f3d5006c21fde7e6b305d5df005977fd454a4e47c4fa63430bd`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/✂️change-alpha-cutoff/🦀️.rs` `85b029bae6f8a490d9f85062e6b5c99c6cef8fcede3019aab59487b8df8a9eeb`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🧵️change-texture/🦀️.rs` `0e973fcc324cb20bbd525666f74c821ef2e889c676811b54f18741d5c82acc45`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🏔️change-normal-scale/🦀️.rs` `97921a979ddc874f312a4d5e7ac373da909b09ead30b6e290959efc2eb9ee1b6`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🌘️change-occlusion-strength/🦀️.rs` `793c36c860a1c2f1681c07d483f5a5a8cced327179a41ae4fe911fc33915d26f`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💎️material/🧩️change-extensions/🦀️.rs` `c481a8686490f29bf113f9bede6150f4b63306a8a0daa1974b29846d93431211`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎨️texture/📝️change/🦀️.rs` `bffabdd1234af369393fc9ecc4e10a314a0a41968e046c079e83e1d17b0f420e`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎛️sampler/📝️change/🦀️.rs` `91b3cbcdfdfc5fe7dcfbfb56d40a1bd995b024b28585bbd4dcaa15c39fc63b9b`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🖼️image/📝️change/🦀️.rs` `da935b8c1326550df7fb5c93a4cac01d10704b10453428bad35928ebbd285d1a`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎥️camera/📝️change/🦀️.rs` `cf3d0dfb93a7332b9c3b2312f45e317670185c24051534c0a64c8b13500a72dd`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎞️animation/🏷️rename/🦀️.rs` `27d1152d0f6dc2644f29a2929ffcaf56f6b15547c470bf08b2b693d44b23d4c6`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎞️animation/🛤️change-channel/🦀️.rs` `ee3a45fb4b093a0e3f81bd19c150e6724c0893083f56f355e7e325c162de1408`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🎞️animation/📈️change-sampler/🦀️.rs` `7e58a00d1b5321eac82e605dca2d903d8f95d0128c1eb15256e7fb982af95b62`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🦴️skin/📝️change/🦀️.rs` `0f3c9d1a94831a54073bc7a911f9ce9a9ce09f9c954c7e1b82f59585f0a08671`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/📐️accessor/🏷️rename/🦀️.rs` `9a3c9f523bd7e28971720b70214e89eec074c467a3bb9204b54df88267fcf10c`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🪟️buffer-view/🏷️rename/🦀️.rs` `4d015af2bf571d36b7a590b10a1cea7d7dc300abe8b06ec869978df5524903af`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💿️buffer/📎️append-bytes/🦀️.rs` `dc0dd14c969b068d40086714ff331bbee6312abc635149d9624af759f3c077cc`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/💿️buffer/✂️remove-bytes/🦀️.rs` `489d1457dae5e7ae3b8a8e73015ddcebf29a067c41a7e18961dea60b34a05645`
