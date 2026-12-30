# Paced SVG downloads

SVG export now handles one page per retained progress step, through the same cancellation check as the other export formats. A whole-document export builds a single stacked `document.svg`, preserving the canvas placement, paper layers, clip ordering and trailing semantic text. An explicit selection keeps requested order and gives each repeated page a distinct name before creating the archive. PNG uses the same occurrence naming rule with its existing extension.

The producer reads each page's paint layers directly. It avoids building an entire canvas scene and repeating the canvas's out-of-window page outline work for each export step. It still renders each individual page synchronously and assembles the final SVG string or ZIP before delivery. The host's existing download cap still governs what the browser can receive.

Pinned Rust parsed both product modules. The exact document writer and page cursor passed type checking with model scene types and no code generation. The working-source gate went from failing to passing; the focused suite passed 455 checks. Independent XML and MuPDF positive and negative controls cover stack order, repeated names and repeated content. Native execution and the product browser output still await an admitted candidate. [Independent SVG witness](SVG-PACED-ORACLE-1459.md)
