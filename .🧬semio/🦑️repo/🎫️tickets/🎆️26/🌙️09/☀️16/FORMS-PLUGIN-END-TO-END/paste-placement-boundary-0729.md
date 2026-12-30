# Paste placement boundary

The failed d92e guest reports one E0308 in declaration/clipboard: the placement result was passed by reference rather than unwrapped. The sealed framework-plugin and extension Rust scan found only that caller and its Result-returning trait default (20261228T072915241Z-71420-5mms54, 20261228T072948296Z-73495-v9t2kp).

The live caller now maps the refusal and propagates it. The Forms play-app paste_placement override returns Result. The initial scan missed it in the historical cut. A later exact hash comparison found the play-app source byte-identical across d92e and fad8, and the override still needs real compilation (20261228T073536837Z-90090-w12gt0). This audit made no product edits or builds.
