# XLSX raster projection

The managed locked WASI check `20261227T102755981Z-61776-m799ej` reported E0425 on the XLSX viewer projection's picture branch. The branch now calls the existing bounded `raster_source` owner, preserving retained-image accounting and localized alt text. The same owner validates PNG and baseline JPEG, and the existing JPEG test exercises the actual retained view with the language-neutral workbook fixture. The next selected WASI check will verify the updated integration.
