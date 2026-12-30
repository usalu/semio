# PNG alpha sampling audit

Layout PNG placement already performs alpha-weighted bilinear interpolation. For each of the four neighboring texels at each subsample, `image_sample` multiplies its alpha by the bilinear weight and applies that product to its RGB contribution. The result divides accumulated RGB by accumulated opacity, supplies the separate coverage opacity to `source_over`, and returns transparent black when coverage is zero. The same placement branch handles ordinary and card image items. The optional source reduction also weights RGB by alpha before calculating its mean.

The language-neutral fixture compares two images with identical visible green and different hidden RGB, plus a pair of partially transparent colors with different opacities. It samples each at 0° and 90°. The standalone Rust probe compiles the live sampler, compositing, affine and reduction functions directly from their source text. Skia separately renders the resizes and Sharp decodes the resulting PNG for the same pixel measurement.

| Source pairs | Rust composited RGBA | Skia RGBA | Straight-RGB control |
| --- | --- | --- | --- |
| Transparent red and opaque green | 128, 255, 128, 255 | 127, 255, 127, 255 | 191, 191, 128, 255 |
| Transparent blue and opaque green | 128, 255, 128, 255 | 127, 255, 127, 255 | 128, 191, 191, 255 |
| Red with alpha 64 and blue with alpha 192 | 159, 127, 223, 255 | 159, 127, 223, 255 | 191, 127, 191, 255 |

All six placement probes and three reduction cases passed. The one-value difference in two composited channels is within the fixture's rounding tolerance. The PNG sampler, tests in the production tree, and sealed POC cut required no changes. The proof uses the standalone Rust functions and independent image library rather than a full native build.

```sh
repo tools exec --light python -- "$TICKET/png-alpha-native-probe.py" "$EXPORT"
repo tools exec --light node -- "$TICKET/png-alpha-skia-oracle.mjs"
```

Native run `20261227T082041881Z-71019-2a6u1d`. Skia and Sharp run `20261227T082041885Z-71018-b2myel`.
