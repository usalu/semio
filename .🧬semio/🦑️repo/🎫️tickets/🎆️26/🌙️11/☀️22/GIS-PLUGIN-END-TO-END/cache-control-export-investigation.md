# Cache Control Export Investigation

The recorded GIS test log reports that the live build tool could not import `repositoryCacheControlDirectoryV1` from the repository cache budget module and used a stored generation instead. The live module now exports that exact function, and its importing callers reference the same module. No source change was needed.

A fresh `SEMIO_LANGUAGE=en repo show targets` invocation did not report the missing export or a stored-generation fallback. It exited with an independent graph admission refusal, so this does not establish that the graph query or GIS build succeeds under the current host load.
