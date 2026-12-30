# Shell renderer source recovery

Restored missing ShellHost, Shell, and Interpreter leaves and their directly imported JSON siblings from identical g1-m01 and g1-server copies. The existing notice-words file and concurrently arrived hex-field fixture were preserved after matching their peer hashes. The two additional ShellHost TSX leaves were also restored.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🟦️.ts`: `524bfe4f979cfee74fde7fc24253d43e3f541fcdfcf533104bf486e67c5c7b3e`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️creation-progress/🟦️.ts`: `99a33dff407eda6dc8d3e956984074d7d35ebe32dc44fc65923358987ce39d4e`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts`: `5c502c8bfb93f08b2b169f888b5dd503e2b99ce355d5beb139b1e1e78799ed5c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts`: `8773b254e36a9770f5d61a33e9d2505ff1f9f7e01fd28a89f3106a4118c31e5d`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧯️blocked-storage/🟦️.ts`: `165c88994169b9b2ba0fafb8ad4f938b9e6f30948a11bddc65a3257bcc79b1af`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔤️notice-words/🟦️.ts`: `f1c1e0a8d2fb93585032bcc905a86d67c75f5df595de870de40ebe183fddd250`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎨️hex-field/🟦️.tsx`: `4c1f702a0b92ff398a67449aef88f07c4bea026a1f6a55476dfc61d4f8b21a16`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🔣️.json`: `d7ee4699495873e4da3fb0d9d7bba2c40e222726bfdb984cbdaa0cd6d0a4dd65`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️creation-progress/🔣️.json`: `3405211dab7aa3a1ec08b4dc6ecc56af51b3636da71ab04a7bbafbfdfb62d7d6`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🔣️.json`: `a3dabbbd71247ca16f4895bfac1bd947389ff99b8ee4a26a9c7dade67b5823ed`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🟦️.tsx`: `7356af68b33086289b0bf6e5cfb780983c300aee4d963571fd9c7fe5f1e08b68`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx`: `aa072d3c6c30a96551e81c287cf67b8f08d720a672b4af029d6a1bca6c2a383a`

The hex test fixture SHA-256 is `f7429c1000f1c8f8bc0f1f5bc3ee46279363111c21cfd091b474bf7f907124c6`. Focused busy sign, held command, and hex vectors passed 13 tests and 19 assertions, receipt `20261227T061823197Z-1174-yv8xzm`. These checks do not exercise end-to-end Shell interaction.
