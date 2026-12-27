# React graph admission of WGPU

Run 20261226T222835835Z-52903-lygkga failed selected graph admission because the WGPU native entrypoint imports an absent generation module. The earlier sealed selected plan at .cache/b/g/m/selected/92b2ad4dac4448d6648e4bbc8827eb3ca1dd1d5463ecde4c35a6464c4a9ca042.json includes WGPU through static project and catalog edges, although the top React release target has no explicit WGPU prerequisite.

The closure implementation at 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts:284 seeds requested tasks; lines 312–322 expand observed source owners, project dependencies, inputs and selected task dependencies; lines 330–331 admit catalog providers declared for consumer roots containing a selected owner; lines 334–336 require any owner with a requested input or required task. The distribution script has no static WGPU entrypoint import.

These observations do not establish which declared dependency or catalog consumer is incorrect, or that its selected inputs are unneeded. No source or authority checks were changed. A safe correction requires tracing the exact admission origin to its declaration and proving the relevant selected task does not consume that input, while independently testing that an explicit native target still requires and validates its complete source.
