# Independent shoebox validation

Four empty rectangular rooms were compared against Pyroomacoustics 0.11.1. All 100 direct, first-order, and second-order path distances and energies agreed within a relative tolerance of 2 × 10⁻⁶ and absolute tolerance of 10⁻¹⁰. Each room used a single source, one listener, and uniform absorption across walls and octave bands. Source and listener positions were interior and asymmetric. [Image method for efficiently simulating small-room acoustics](https://jontalle.web.engr.illinois.edu/Public/Allen-pdf/AllenBerkley79.pdf) [Pyroomacoustics 0.11.1](https://pypi.org/project/pyroomacoustics/0.11.1/)

The comparison integrated squared per-path pressure coefficients with geometric spreading and used each room’s modeled speed of sound. It therefore compares incoherent geometric energies. The 40th-order reference returns 88,641 images per scene. Increasing the order from 32 to 40 changed reference C50 by at most 0.009 dB and centre time by at most 0.5 ms in these cases. No measured-room impulse was used. [Pyroomacoustics shoebox model](https://github.com/LCAV/pyroomacoustics/blob/master/pyroomacoustics/room.py)

| Room, dimensions and absorption | Studio C50 (dB) | 40th-order C50 (dB) | Studio Ts (ms) | 40th-order Ts (ms) |
| --- | ---: | ---: | ---: | ---: |
| Treated, 6 × 5 × 2.7 m, 0.50 | 10.11 | 17.31 | 13.23 | 10.40 |
| Moderate, 10 × 8 × 3 m, 0.20 | 5.94 | 2.35 | 34.14 | 54.34 |
| Absorptive, 6 × 5 × 2.7 m, 0.80 | 13.61 | 37.43 | 6.03 | 2.77 |
| Large, 20 × 12 × 6 m, 0.20 | 5.11 | −1.33 | 51.82 | 99.34 |

Studio adds a Sabine-based diffuse tail 80 ms after the direct arrival, which also affects C50 and centre time. The 40th-order reference models specular paths throughout the decay. These distinct assumptions can yield substantially different late metrics. The benchmark verifies early geometry and attenuation and quantifies the disagreement between models. It does not establish accuracy against measured rooms. Separate specular and diffuse analyses can be compared explicitly using this same benchmark.

Run the fixture generator with `repo tools exec --light bun -- <ticket>/image-source-cases.mjs`, then use `repo tools exec --light uv -- run --no-project --python 3.14 --no-build --with pyroomacoustics==0.11.1 -- python <ticket>/image-source-oracle.py <ticket>/🗑️generated/image-source-cases.json`. Set `UV_CACHE_DIR` to an absolute path below the ticket’s generated directory. The reference run was `20261230T055718685Z-41512-uood7o`. [Fixture generator](image-source-cases.mjs) [Independent test](image-source-oracle.py)

## Higher-order implementation

The new Studio specular mode matches the independent specular reference for C50, C80, D50, DRR and centre time in the four order-40 rooms above, broadband and by octave. It also matches six asymmetric absorption profiles in an order-18 room with 8,473 paths per octave, plus the combined broadband result. Test run `20261230T060424343Z-65249-phq000` used an absolute metric tolerance of 2 × 10⁻⁶ and a relative tolerance of 2 × 10⁻⁷ to account for the library’s attenuation precision. Studio retains the separate diffuse-tail model for headphone auralization and its original analytics panel.
