# Rust Image Collector Wait

On December 13 at 07:48 Pacific, Play release run `20261213T145634223Z-5952-hu09no` was waiting on its Surface WebAssembly stage. The repository lease registry showed the exact dependency chain below. The Play parent already held a shared Rust image lease and waited for its Surface child to finish. The lease registry showed no cycle because that parent wait was outside the lease registry.

| PID | Repository operation | Rust image lease |
|---:|---|---|
| 36053 | Play site build | Shared holder |
| 50750 | Fleet cache image collection, `repo cache gc` | Exclusive waiter behind 36053 |
| 57071 | Surface WebAssembly child of 36053 | Shared waiter behind 50750 |

The collector was an isolated fleet `cache-images` subtask. Available disk space was about 22 GiB, above the Warden's 14,495,514,624-byte hard reclaim threshold. At 07:49, the exact queued collector child was sent SIGINT after reconfirming command identity, parent, live queue and free space. It exited, the queue cleared, and both the Play parent and its Surface child acquired or retained their shared leases. The independent `caffeinate` PID 52096 and Play supervisor PID 5943 both held their idle-sleep assertions.
