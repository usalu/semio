# Preview graph value contrast

The graph numeric text now uses currentColor, exactly the caption foreground; its bold weight and slider accent remain unchanged. The neutral preview-locales fixture declares that fill, checked for actual 2D and 3D labels in RTL/jsdom. The isolated real component test failed both cases before the one-attribute change (20261228T114509044Z-44745-uds4re) and passed 2/2 afterward (20261228T114522112Z-45280-n48c5p). The same assertion was added to the existing full site test file.

The full site suite was attempted but cannot collect: the current shared ShellScope imports absent 🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts (20261228T114448822Z-43797-9jhqin); that shared dependency is outside this scoped change. No browser/build was run.

For the installed b216 CSS declared light defaults, standard sRGB luminance calculation gives #ff344f on #f7f3e3 approximately 3.22:1 and fallback foreground #001117 on #f7f3e3 approximately 17.28:1. These are declared-color calculations, not a measured rendered result or an accessibility compliance claim; user theme overrides can change the foreground. Receipts 20261228T114530056Z-45638-s6dxzr, 20261228T114540278Z-46182-6x68tw and 20261228T114544881Z-46361-dkpxp8.
