# Shared editor file reads

NodeGraph's operator editor and InkCanvas import the same hook for asynchronous local file reads. The owner was missing locally. Fleet g1-m21 returned the exact 1,002-byte owner with SHA-256 `a1bd26336436b5f6b570a4700299a56f5609556d05a42aca3b99e59fc409403e`, verified on exclusive creation (`20261227T061725138Z-93856-oxdllt`).

The focused test failed on the missing source (`20261227T061709638Z-92558-vkrl1y`), then passed five neutral cases and ten assertions (`20261227T061725373Z-93855-xeu088`). It mounts the actual hook in React with jsdom's FileReader, independently computes UTF-8 data URLs with NodeBuffer, and covers completing a read, replacing it after cancellation, explicit cancellation, disposal on unmount, and simultaneous same-editor reads. Integrated file editing and graph previews are still pending.
