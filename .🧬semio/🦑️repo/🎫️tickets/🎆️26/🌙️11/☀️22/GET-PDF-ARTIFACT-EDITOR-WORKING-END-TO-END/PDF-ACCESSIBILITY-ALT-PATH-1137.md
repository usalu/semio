# Alternative-text path editing

The editor now copies the selected indirect structure object once and follows its inline `K` path iteratively to update only the `Alt` field. It checks the exact object number and generation, and refuses duplicate owners before allocating a copy. Invalid paths and non-structure targets produce no replacement.

The previous implementation exceeded the copy bound on the nested sibling fixture in `113626181Z-82536-w45rjr`. The current exact excerpt matched six language-neutral JavaScript oracle cases in `113727166Z-93570-rkh1yx`, including a 26-level inline chain copied once into 55 object values. The test also checked exact generation, original value preservation, and duplicate ownership with zero copies.

This is the edit path only. Structure-review traversal and the full natural PDF edit/save/reopen browser remain separate validation work.
