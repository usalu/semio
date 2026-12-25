"""🚥️ Applies the loading wiring by exact replacement to the build tree and the live tree; never copies a file over a differing one. Usage: python3 -I boot-wire.py"""
import os, re, shutil

LIVE, BUILD = "/Users/ueli/Documents/semio", os.path.expanduser("~/.rb/pg")
F = "🧰️framework/"
OS = F + "🛍️products/💻️os/🔨️modules/"


def edit(root, path, old, new, count=1):
    file = os.path.join(root, path)
    text = open(file, encoding="utf8", newline="").read()
    if "\r\n" in text:
        old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
    if new in text and old not in text.replace(new, ""):
        return
    if text.count(old) != count:
        raise SystemExit(f"{file}: {text.count(old)} matches of {old[:60]!r}")
    open(file, "w", encoding="utf8", newline="").write(text.replace(old, new))


for path in (F + "🔨️modules/🚥️boot-progress", F + "🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚥️boot-progress"):
    shutil.copytree(os.path.join(BUILD, path), os.path.join(LIVE, path), dirs_exist_ok=True)

SITE = F + "🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts"
BUILDER = OS + "🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts"
WORKER = OS + "🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts"
KERNEL = F + "🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts"
for root in (BUILD, LIVE):
    edit(root, SITE, "  readonly cnameHost?: string;\n};\n\nconst SEMIO_HOST_TEXT_SEPARATOR",
         "  readonly cnameHost?: string;\n  /** 🚥️ Shows the boot progress until `ready` matches and names the `requirements` the browser lacks. */\n  readonly boot?: Parameters<typeof bootProgressVitePlugin>[0];\n};\n\nconst SEMIO_HOST_TEXT_SEPARATOR")
    edit(root, SITE, "    ...staticDeployMarkerVitePlugins(spec.cnameHost),\n    {", "    ...staticDeployMarkerVitePlugins(spec.cnameHost),\n    ...(spec.boot ? [bootProgressVitePlugin(spec.boot)] : []),\n    {")
    file = os.path.join(root, SITE)
    text = open(file, encoding="utf8", newline="").read()
    if 'from "../🚥️boot-progress/🟦️.ts"' not in text:
        anchor = re.search(r'^import \{ PLAYGROUND_PLAY_BOOT_REVEAL_SCRIPT.*?(\r?\n)', text, re.M)
        open(file, "w", encoding="utf8", newline="").write(text[:anchor.end()] + 'import { bootProgressVitePlugin } from "../🚥️boot-progress/🟦️.ts";' + anchor.group(1) + text[anchor.end():])
    edit(root, BUILDER, '      title: "semio · os",\n      entry: options.browserEntry,\n',
         '      title: "semio · os",\n      entry: options.browserEntry,\n      boot: { requirements: ["webassembly", "jspi", "workers", "decompression", "webgl2", "secure-context"], ready: "#root [data-ui-node-id]" },\n')
    edit(root, WORKER, '} from "../../🧾️contract/🟦️.ts";\n', '} from "../../🧾️contract/🟦️.ts";\nimport { BOOT_PROGRESS_CHANNEL, trackBootDownload } from "../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";\n')
    edit(root, WORKER, "${ShardCoreModules.toString()}\n", "${ShardCoreModules.toString()}\n${trackBootDownload.toString()}\n")
    edit(root, WORKER, "  const response = await fetch(url);\n", "  const response = trackBootDownload(url, await fetch(url), ${JSON.stringify(BOOT_PROGRESS_CHANNEL)});\n")
    text = open(os.path.join(root, KERNEL), encoding="utf8", newline="").read()
    start = text.find("/** 🪶️ GUESTSLIM (design-runtime.md §3): the typst default font set")
    if start >= 0:
        end = text.index("/** 📦️ The default package asset fetch", start)
        open(os.path.join(root, KERNEL), "w", encoding="utf8", newline="").write(text[:start] + text[end:])
    edit(root, KERNEL, "options.fetchAssets ?? defaultGuestSlimAssetFetcher;", "options.fetchAssets ?? (async () => []);")
    file = os.path.join(root, KERNEL)
    text = open(file, encoding="utf8", newline="").read()
    text = re.sub(r'^import \{ FONT_ASSET \} from .*?\r?\n', "", text, flags=re.M)
    if "publishedPageUrl(" not in text:
        text = re.sub(r'^import \{ publishedPageUrl \} from .*?\r?\n', "", text, flags=re.M)
    open(file, "w", encoding="utf8", newline="").write(text)
