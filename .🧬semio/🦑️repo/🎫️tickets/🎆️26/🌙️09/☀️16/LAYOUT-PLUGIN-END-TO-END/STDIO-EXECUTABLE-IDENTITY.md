# Stdio Executable Identity Compile Fix

Stdio contract assembly previously attempted to derive executable identity from a name, but executable identity now requires an actual function pointer. The assembly constructor now receives that identity explicitly. Codec capabilities bind their validated native factory; IDML mutation capabilities bind their real shared mutation executor. The bundled schema-only test explicitly supplies a fixture function. No synthetic name identity or compatibility constructor remains. Native verification is owned by the central build.
