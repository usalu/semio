# Frozen axis recovery

The live table window kit unconditionally mounted frozen-axis.rs and also mounted frozen-axis-test.rs under cfg(test); both and the test JSON fixture were absent. The exact g1-m08 parent matched the live parent byte for byte (SHA-256 89298de7772c9a90f307d0d0ae1dd5ed5f7638bc2a1e85fd5e5e7adb1991d0ba). The two source files and fixture were restored from that same peer with exclusive creation after rechecking the parent.

Peer SHA-256: frozen-axis.rs 441fde6997f7af17d36714e43e3bbd6b366d139bb613408aa17f1310c548881e; frozen-axis-test.rs 8e5413352c34a9bb11a6e4b9e7c705ce66b288f6bd34645233dd3b5957f88202; fixture 3bb40399521bd0c2bf5a94cefa84565b679216d1ce4665e55ab0aa5c97862296.

An independent JavaScript check passed all nine neutral projection vectors. A standalone Rust fixture probe is queued under the normal capacity governor; no heavy Cargo build was started.

The standalone Rust probe compiled under the normal capacity grant (20261227T073350943Z-14635-hzrxn8) and passed all nine neutral vectors plus the usize overflow boundary (20261227T073436742Z-17712-2tslmg).
