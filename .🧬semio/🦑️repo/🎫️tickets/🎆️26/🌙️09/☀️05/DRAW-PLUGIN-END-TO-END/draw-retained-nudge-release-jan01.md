# Lost key release in Draw's retained nudge commands

Draw's held command dispatcher is a separate path from the canvas-local nudge preview. It groups actual key presses into retained steps and a terminal commit. A missing keyup could keep that press open indefinitely. The dispatcher now uses the same 2.2-second inactivity limit as the local canvas. A repeat renews the limit. The timeout uses the normal commit route, which queues owed steps before the commit on the originating shell. A normal release, cancellation or owner change clears the old deadline.

The language-neutral timing fixture reproduced a stuck retained press in `20270101T135122544Z-99832-aabxe7`. Two Vitest fake-clock tests passed in `20270101T135237100Z-16630-1llqzz`. They cover a blocked first step, a repeat that renews the deadline, a late release, and cancellation before switching windows. Thirteen existing held-command tests passed in `20270101T135152975Z-6904-vycd8n`, and the eight Draw chord cases passed in `20270101T135302883Z-22264-yr0pit`.

Chromium and WebKit passed the updated fixture in `20270101T135347961Z-31965-tjd4f0`. Trusted keyboard events reached the actual shell queue and produced two retained steps followed by one commit despite the missing release. The fixture records the commands at the guest boundary. Durability and the native repaint after a failed commit still require the mounted production browser run.

At the chain check `20270101T135257361Z-20792-13qkys`, the native production build remained in memory admission and the Rust regression continued compiling. The Pages checkout still served its preview.
