# Cut9 Browser Acceptance

Firefox acceptance completed at 19:45 CET on December 2, 2026. All 19 scenarios passed 930 steps. Three World chains passed 375 further steps across nine utility probes and three full World runs. All selected reports had zero console errors.

## Verified publication

- Sealed source `sha256:b324cabdd8bb86860bdcb80fafef2c0c4b59f458e371c9e25b934803455cab15`
- Process WASM `74043f0ab868ea7b01453a9b3f254733b409319dd25ce3ae844aa200a9324ed0` with provenance `fe67d67d8641a08d4642b7762476458ac0f105ef316eae9a8fe3906db62bcf44`
- Robotic WASM `c47a6e96eb29ef47dc48e7f2cd5c31901379f00662b6167ecb27cb86a16dd4ac` with provenance `6a16944477a88afe2eb181977dc010cf557272998e005b6428450808acd177f2`
- Verified composite SHA-256 `ddd92a7314bce688129d8d07dbbf08c92a1f1ff702e5a057c781e28f0e77471b`

## Scenario receipts

| Scenario | Steps | Run tag |
| --- | ---: | --- |
| cancel-load | 17 | `d1202cut9-repair-heavy-cancel-load` |
| docs | 27 | `d1202cut9-main-docs` |
| history | 25 | `d1202cut9-repair-light-history` |
| historyedit | 32 | `d1202cut9-repair-heavy-historyedit` |
| interactions | 16 | `d1202cut9-repair-heavy-interactions` |
| load-trace | 5 | `d1202cut9-repair-heavy-load-trace` |
| machines-all | 349 | `d1202cut9-main-machines-all` |
| machines-concrete | 65 | `d1202cut9-repair-heavy-machines-concrete` |
| machines-import | 34 | `d1202cut9-main-machines-import` |
| machines-metal | 74 | `d1202cut9-main-machines-metal` |
| machines-robotic | 65 | `d1202cut9-repair-heavy-machines-robotic` |
| machines-update | 14 | `d1202cut9-main-machines-update` |
| panels | 13 | `d1202cut9-main-panels` |
| place | 9 | `d1202cut9-main-place` |
| role-cycle | 29 | `d1202cut9-repair-heavy-role-cycle` |
| steps | 40 | `d1202cut9-main-steps` |
| transfer | 23 | `d1202cut9-main-transfer` |
| viewer | 16 | `d1202cut9-main-viewer` |
| world | 77 | `d1202cut9-main-world` |

## World chains

| Round | Utility probe steps | Full World steps | Run tag |
| --- | --- | ---: | --- |
| 1 | 16 + 16 + 16 | 77 | `d1202cut9-repair-chain-1` |
| 2 | 16 + 16 + 16 | 77 | `d1202cut9-repair-chain-2` |
| 3 | 16 + 16 + 16 | 77 | `d1202cut9-chain3-final-2` |

The browser composite used fresh reports for cases interrupted by host capacity and preview failures. The earlier attempts remained recorded until generated cleanup. The browser phase then verified the served identities again, stopped the owned preview and released native validation.

[Acceptance history](acceptance-resume-2026-12-02.md) · [Independent test audit](cut9-test-change-audit.md)

## Final installed-package and report identities

At 00:15 CET on December 3, the publisher verified both installed modules and their runtime support again. The Process and Robotic WASM and provenance result was byte-identical to the December 2 recheck. The installed package paths inspected were regular files and directories and contained no symlinks into the ticket's generated output.

The composite reports all 1,305 steps and zero errors across these 31 report files. Each report was independently checked against its recorded SHA-256 before generated output cleanup. The chain status digests in round order are `63964b78f0630df094533c9717f162a00e1ccefd6f6c39c8791d6eadabb92492`, `eafd63796f2cf980b93593ebc28dfae3193bb1fd8184b76159a9aa8843a1bd6f`, `a48d232991a7bd58b302074751a74c1147eda541a9833ab66376fe426f86f956`.

| Case | Steps | Scenario SHA-256 | Report SHA-256 |
| --- | ---: | --- | --- |
| cancel-load | 17 | `f92ec8604d1577cd51d571b5037ebd7f7b5633399befe02cffae962ae893c6c1` | `82364208e59dbe8d82642d7510c9feab53576b4855bbbb85bd60f9ff63ab1880` |
| docs | 27 | `e8259a632d2c00d7acfc5560340548cb56b7a69789ac667c7bc948ce873db105` | `079ee1f7ef5856c862b750168eb117b24ff1b44c493152bc119b780eaab2f58d` |
| history | 25 | `5ef5ef7df11c7772de1d3451696ac7dccc4f810c2cc41ca0841cf659ff9529db` | `18f98076ed4932b97a4fabdfbfb263e9b767355399bd583ccecaac65ffd96b95` |
| historyedit | 32 | `4f39407edf6e79b90fc5a332e3349c969df234212bf36c48915e37c4c2277048` | `a5fd38d72c22c963af0e5d955ab61dc321d0eaf216001684f8367c988dd52aa0` |
| interactions | 16 | `b3f694a68d0240a1e3081d4ea87892dcad292ea2a4ee95eddea17934feb8c5e6` | `1825bc75b5ba503d509495e1ab4dbff712c901a2f5e0fdf58491e6434457cf5c` |
| load-trace | 5 | `64c498118b46ae4e6184bb56441efa9b5893b62774b83541fb4ad0c5c90a68e8` | `587d86684243f2a961156c3daaf80d2d7141584e9cc4b80db19bf67402f7e42c` |
| machines-all | 349 | `3fd44097ebc65394e9a12ec9ce609cc5507c53627fdf0088c4d9ae9b06ae55cf` | `755cb7fed1d5e855bcb9b4ee9a8d751de5831f37882bf9169bfb8d8a38b05fcf` |
| machines-concrete | 65 | `6c5197e8dc1b3a856c466a7324e03b7396272d827dbe14944c2d79a2c0d76c4d` | `aa375eda9d2224c27c2acf93d0a46a896284a1a748ac6075dd09577c3c1a70ca` |
| machines-import | 34 | `20ea2e19328fcc42c402038048aa6769da6d4e0e26f090f956237187db64edab` | `8772d8491bad29a7e242388f94cc95e5c0db8fc6c722fca2416eacdba70ab311` |
| machines-metal | 74 | `965fdf3b0f2518fdbd4226fb283133442a780cb5555e1e49ad9b9765334e3f53` | `877661e6b011f7c7f758bbe9650aa223fd85245093a754d274719c10ea89142f` |
| machines-robotic | 65 | `5ceb37236d5494d044981518e77d4f21601f59f8b99b77a03f46afda5d9e49e8` | `2a8d67aff5c235a63bfe5c041bdbc81f11edb390623e69bf6c8d4b33041a0bb4` |
| machines-update | 14 | `0bfafdac69b5a7eb992b75cd2b65d770559a44a6278e21078b4b0d1900f07356` | `4d47ac31c56deef721cecd72073eac0b5a102941caf977cfacc51c4be642bd58` |
| panels | 13 | `5b6a37efaf2ad6771da9868410235fbd5b0c6fe046aac45ff223f733f9ba15d3` | `e0d42f03c35acf7b5cc98f5a881113e55cd9d4d948b81ff0ca13df318b95bdfe` |
| place | 9 | `66757baed5cc1bdadeeab7b997efc9e5ca63429b84bf02a175ef5aef58ea89a2` | `ba284ca5cb3147c78952c69a24b84366de0d2dee42c78d27568cd8826d1f5244` |
| role-cycle | 29 | `2a8d45a5a657f47823b20c22eb03a6eed25cce8a0e0e1a4d081aacb7eca2fdd4` | `5de17db6a952eb80612caf104cd267a6e94eda401b706aeabdfe34a080c06139` |
| steps | 40 | `8057379653f14888b74387735fd2b8c4a5d6d1218fe67cb25b99539165004caa` | `b2f1ff837d7ae070f65e89c08cf7575611d91768073d8ce3f059a1c499058dcf` |
| transfer | 23 | `67cf46c20a2146d1260d50154ff86c9e1ecb5d7df6a28a0756df825ee97046d7` | `daeb46b6e027c2b7098ea66294ffd086c193dbfa1dc6b89da20877d9f10ab133` |
| viewer | 16 | `41c98176a071cefed0a149eb67c2d6f3c1e00049bcdab61eeba335129dc60a33` | `f2008bfcf56b7ccdb02bfeba05346e349c6b312aca641ca9c833dfd6318d86a0` |
| world | 77 | `12f087a80f88ae255ac52307aa4354cd1d2ebdabbf2305bd1b89c29d4d07ae60` | `cae04a2cd3998e44ff1e36be82ac877b6f2c07c57551522643b8acdf1d537c70` |
| World chain 1, utility-1 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `62129e2545c09e69e47d417b401f871928f285781290f99b7c8300e925c9540a` |
| World chain 1, utility-2 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `67ac81e18bef19a2e80eb6ee845d2f30993b861c2e27c15e9a9d6c87ee95e80d` |
| World chain 1, utility-3 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `8ab49b89cd32a5c3b3ce218014cc122a08ef94b7a2bd9fec4f04e38cdeeac576` |
| World chain 1, world | 77 | `12f087a80f88ae255ac52307aa4354cd1d2ebdabbf2305bd1b89c29d4d07ae60` | `e5077b88c2d1af8cfb368b8b1b5158ea086072d6a52ef1f92b449c25eeb98dc0` |
| World chain 2, utility-1 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `a9e5e673d2241d9b682356bf834295a0ebeeaae03916fbda236f54c2939364f3` |
| World chain 2, utility-2 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `0d3beaf3923126db2ccc87082a919da158655aa7b8fbba6b8493974b1478a744` |
| World chain 2, utility-3 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `ee612e900e2ef2bd12d157dc437db7334709d95f77fd0db8d7eb38c680b600b5` |
| World chain 2, world | 77 | `12f087a80f88ae255ac52307aa4354cd1d2ebdabbf2305bd1b89c29d4d07ae60` | `6d9afd91f3fb8617b253033d5ac78c241bebbefded80706b7f4f0ed39a74d816` |
| World chain 3, utility-1 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `21a7ca184c419eeb7ad771c654023b76df4db9341b1d8066863b72656e2253ba` |
| World chain 3, utility-2 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `122582063f2da8e507ee2972371ef0618a3b4b55b0748d2d775f07debb24acad` |
| World chain 3, utility-3 | 16 | `11e5205e8301b9d06f578fb48a3ffe682c65640402524ad4bbc011f54ca8aaf8` | `3a0c8f9ebb1eef1b0e5fee515e80b439d88d338f6d66ae3d776b37f4aa8feb2b` |
| World chain 3, world | 77 | `12f087a80f88ae255ac52307aa4354cd1d2ebdabbf2305bd1b89c29d4d07ae60` | `4329c5665ec817bf4ce0e50bf34c1ce33a2e6e72fcd413cd3a6a18dc1b1c73ac` |
