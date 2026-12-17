# Viewer editable archive

Headed normal React run `20261213T182613112Z-10981-864tub` exited zero on 6186. The test applied real Bucket and Brush edits, switched to Viewer, and downloaded an editable document archive using the public command. An independent browser context imported it in Editor and resolved the same painted asset. The complete 512 × 512 RGBA export matched the edited image before the mode switch, including alpha.

[Headed fixture](viewer-archive-browser.ts)
