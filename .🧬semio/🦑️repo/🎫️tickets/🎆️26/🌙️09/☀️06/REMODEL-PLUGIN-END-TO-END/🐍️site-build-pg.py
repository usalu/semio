"""🌐️ Lets the static distribution of an app without board sessions leave out the puzzle engine, in a playground copy. Usage: site-build-pg.py <tree>; idempotent."""
import pathlib, sys
root = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
def swap(path, old, new):
    text = path.read_text()
    if new in text:
        return
    if text.count(old) != 1:
        sys.exit(f"{path.name}: anchor found {text.count(old)} times")
    path.write_text(text.replace(old, new))
swap(root / "🏗️builder/🌐️vite/🟦️.ts", 'facet:command==="build"?"distribution":', 'facet:command==="build"?(sourceEngineFacet==="renderer"?"renderer":"distribution"):')
swap(root / "🚚️distribution/📜️script.ts", 'command:"build",engines:"distribution"}', 'command:"build",engines:playground.pluginId==="puzzle"?"distribution":"renderer"}')
script = root / "🚚️distribution/📜️script.ts"
swap(script, 'await receiveScriptProcessInvocation(process.env, original', 'await receiveOrOpenScriptProcessInvocationV1(process.env, "os-distribution", original')
swap(script, 'import { receiveScriptProcessInvocation } from', 'import { receiveOrOpenScriptProcessInvocationV1 } from')
swap(root / "🏗️builder/🌐️vite/🟦️.ts", 'const distributionLayout = command === "build" ? ', 'const distributionLayout = command === "build" && process.env.SEMIO_STATIC_SITE !== "1" ? ')
swap(root / "🏗️builder/🌐️vite/🟦️.ts", 'flowBrowserDeliveryV1(repoRoot,productsRoot,{version:1,mode:buildMode,command})', 'flowBrowserDeliveryV1(repoRoot,productsRoot,{version:1,mode:buildMode,command:process.env.SEMIO_STATIC_SITE==="1"?"serve":command})')
swap(root / "🏗️builder/🌐️vite/🟦️.ts", 'const distributionRollupOutput = distributionLayout && {', 'const distributionRollupOutput = process.env.SEMIO_STATIC_SITE === "1" ? { entryFileNames: "assets/entry-[hash].js", chunkFileNames: "assets/chunk-[hash].js", assetFileNames: "assets/asset-[hash][extname]" } : distributionLayout && {')
components = root / "🚚️distribution/🔌️components/🟦️.ts"
swap(components, '...canvasRuntimeAssetSources(repositoryCachePartitionRootDataV1(workspace, "products"), plan.profile),', '...canvasRuntimeAssetSources(repositoryCachePartitionRootDataV1(workspace, "products"), plan.profile).filter(source => process.env.SEMIO_STATIC_SITE !== "1" || existsSync(join(source.root, ".semio-artifact.json"))),')
swap(components, 'import { join } from "node:path";', 'import { existsSync } from "node:fs";\nimport { join } from "node:path";')
swap(components, 'browserArtifactVitePlugin(productionBrowserSources(workspace, plan))', 'browserArtifactVitePlugin(productionBrowserSources(workspace, plan), { gzipComponentCores: process.env.SEMIO_STATIC_SITE === "1" })')
