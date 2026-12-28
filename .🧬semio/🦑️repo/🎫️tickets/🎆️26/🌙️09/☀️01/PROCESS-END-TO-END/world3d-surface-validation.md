# World3d inline-surface validation

The shared fixture rejects a malformed normal index, and the renderer continues to throw for that geometry error. Its material coefficient behavior is separate: the surface-material contract and its material-fault suite default NaN metallic to 1, keep geometry, and match the installed Three material behavior. The prior assertion that NaN throws was stale; the inline suite now checks the actual fallback and disposal.

The status pane can receive both an absent-geometry fault and a material or texture fault with geometry still present. Its old English and German wording described both as material failures, contrary to the shared fixture and the absent-geometry case. It now distinguishes unavailable surface geometry from recoverable material/texture failures and preserves their respective bilingual messages.

The focused Vitest baseline failed two of twelve tests in run 20261227T081424200Z-36053-fkj46c. After the change, run 20261227T081835120Z-44533-83wp8i passed all twelve. Run 20261227T082001229Z-47366-b3qdjp again passed all twelve with coverage using a genuinely rejected material and retained geometry.
