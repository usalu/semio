from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx")
s=p.read_text()
a='''    const invokingOwner = invoking === null ? null : core.captureProgramEffectOwner(invoking);
    const flow: PickedFileFlowPortV1<{ readonly handle: PluginWasmHandle; readonly app: AppDefinition }, File> = {'''
assert s.count(a)==1
s=s.replace(a,'''    const invokingOwner = invoking === null ? null : core.captureProgramEffectOwner(invoking);
    const planRead = (owner: { readonly handle: PluginWasmHandle; readonly app: AppDefinition }, size: number) => {
      const format = naturalFileFormatV1(owner.app);
      if (format === null) return null;
      const input = naturalFileMediaInputV1(format.formatKind);
      const paged = usePagedNaturalFileV1(format.binary, size, input.maximumBytes, naturalFilePagedMaximumV1(owner.app), NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES, owner.handle.openNaturalSource !== undefined);
      return { format, input, paged };
    };
    const flow: PickedFileFlowPortV1<{ readonly handle: PluginWasmHandle; readonly app: AppDefinition }, File> = {''')
a='''      admit: (owner, picked) => {
        const format = naturalFileFormatV1(owner.app);
        if (format !== null && format.extension.includes(".", 1) && matchingFileExtensionV1(picked.name, [format.extension, ...naturalFileOpenExtensionsV1(owner.app)]) === undefined) return "format-unresolved";
        const paged = owner.handle.openNaturalSource !== undefined && picked.size > 0 && picked.size <= Math.min(naturalFilePagedMaximumV1(owner.app), NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES);
        return format !== null && !paged && picked.size > naturalFileMediaInputV1(format.formatKind).maximumBytes ? "file-too-large" : null;
      },
      importInto: async (owner, picked, task) => {
        pickedName = picked.name;
        const format = naturalFileFormatV1(owner.app);
        const importMedia = owner.handle.importAppMedia;
        if (format === null || importMedia === undefined) throw new Error("natural-file.importer-unavailable");
        converted = naturalFileConvertsV1(owner.app, format);
        task.signal.throwIfAborted();
        const input = naturalFileMediaInputV1(format.formatKind);
        const paged = usePagedNaturalFileV1(format.binary, picked.size, input.maximumBytes, naturalFilePagedMaximumV1(owner.app), NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES, owner.handle.openNaturalSource !== undefined);'''
assert s.count(a)==1
s=s.replace(a,'''      admit: (owner, picked) => {
        const plan = planRead(owner, picked.size);
        if (plan === null) return null;
        if (plan.format.extension.includes(".", 1) && matchingFileExtensionV1(picked.name, [plan.format.extension, ...naturalFileOpenExtensionsV1(owner.app)]) === undefined) return "format-unresolved";
        return !plan.paged && picked.size > plan.input.maximumBytes ? "file-too-large" : null;
      },
      importInto: async (owner, picked, task) => {
        pickedName = picked.name;
        const plan = planRead(owner, picked.size);
        if (plan === null) throw new Error("natural-file.importer-unavailable");
        const { format, input, paged } = plan;
        converted = naturalFileConvertsV1(owner.app, format);
        task.signal.throwIfAborted();''')
a='''        if (picked.size > input.maximumBytes) throw new PickedFileRefusedV1("file-too-large");
        const bytes = await readBlobBytesBoundedV1(picked, {'''
assert s.count(a)==1
s=s.replace(a,'''        if (picked.size > input.maximumBytes) throw new PickedFileRefusedV1("file-too-large");
        const importMedia = owner.handle.importAppMedia;
        if (importMedia === undefined) throw new Error("natural-file.importer-unavailable");
        const bytes = await readBlobBytesBoundedV1(picked, {''')
p.write_text(s)
