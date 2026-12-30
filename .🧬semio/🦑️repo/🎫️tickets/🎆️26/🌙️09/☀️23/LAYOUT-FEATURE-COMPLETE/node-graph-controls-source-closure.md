# Node graph controls source closure

The retained React Layout host stopped in Vite after transforming 394 modules because NodeGraph imported a missing local controls module. The retained fdfe source had separate inline evaluation, cluster and presence controls. The current caller places these and the keyboard controls inside one component. The checked-in keyboard-connection integration witness requires the component to carry both `data-graph-controls` and `data-shared-border-frame`. Its child sections disable their own frames.

The new owner implements that contract with the existing vertical shared-border row. It places the frame at the upper left of the relative, clipped graph host and bounds it to the available width. The caller still sets control visibility, order and actions.

Repository-relative owner path

```text
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️controls/🟦️.tsx
```

The live file fingerprint at recovery was `e6c5c2dfd8021171ea52caa399361e9ea778003623e466df5b9626f78d2610c8`.

The neutral fixture in [node-graph-controls-fixture.json](node-graph-controls-fixture.json) supplies the expected section identities, labels and order. The focused React render passed in run `20261227T070846617Z-2566-zon4ka`. JSDOM independently parsed the markup and verified the single shared frame and expected child DOM. Full retained-host packaging is tracked with the parent release run.
