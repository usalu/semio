# Fleet Upload Linkage

The fleet client imported `uploadBlobSizeV1` and `UploadBlobV1` from the wire module, but neither existed. The client owns the HTTP upload contract and accepts both byte arrays and blobs; its size calculation now uses their native byte lengths.

A direct Bun import reproduced the missing export before the change. Afterward, a real client with a mock fetch successfully uploaded both `Uint8Array` and `Blob` bodies with their contents intact.

The repository-managed focused Bun invocation passed both client tests (two passed, zero failed). A separate import of the live consumer exposed its expected named exports. The full registered Draw TypeScript rerun is session 10412.
